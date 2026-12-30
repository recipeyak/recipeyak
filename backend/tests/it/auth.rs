//! Authenticating requests with the session cookie, exercised through
//! an endpoint that requires a user.

use std::sync::Arc;

use crate::common::{
    TestApp, TestDb, create_account, create_user, execute, login, query_one, sha256_hex,
};
use axum::http::StatusCode;
use sentry::protocol::EnvelopeItem;

const URI: &str = "/api/v1/calendar/?start=2026-10-01&end=2026-10-07";

#[tokio::test]
async fn request_without_session_cookie_is_not_authenticated() {
    let db = TestDb::new().await;
    let app = TestApp::new(&db);

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "not_authenticated");
}

#[tokio::test]
async fn request_with_unknown_session_key_is_not_authenticated() {
    let db = TestDb::new().await;
    let app = TestApp::new(&db).with_session("doesnotexist12345");

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn request_with_valid_session_is_authenticated() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let session_key = login(&db, account.user_id).await;
    let app = TestApp::new(&db).with_session(&session_key);

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::OK);
}

#[tokio::test]
async fn legacy_unhashed_session_authenticates_without_mutating_db() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let other_key = login(&db, account.user_id).await;
    let legacy_key = "legacyrawsessionkey1234567890123";
    execute(
        &db,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity, user_id)
         VALUES ($1, '', now() + interval '1 day', now() - interval '2 hours', $2)",
        &[&legacy_key, &account.user_id],
    )
    .await;
    let app = TestApp::new(&db).with_session(legacy_key);

    assert_eq!(app.get(URI).await.status, StatusCode::OK);

    let sessions = app.get("/api/v1/sessions/").await.json();
    let current = sessions
        .as_array()
        .unwrap()
        .iter()
        .find(|session| session["current"] == true)
        .unwrap();
    assert_eq!(
        current["id"],
        sha256_hex(&format!("session-id:{}", sha256_hex(legacy_key)))
    );

    assert_eq!(
        app.delete("/api/v1/sessions/").await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(app.get(URI).await.status, StatusCode::OK);
    assert_eq!(
        TestApp::new(&db)
            .with_session(&other_key)
            .get(URI)
            .await
            .status,
        StatusCode::FORBIDDEN
    );

    let row = query_one(
        &db,
        "SELECT session_key, last_activity > now() - interval '1 minute' FROM user_sessions_session",
        &[],
    )
    .await;
    assert_eq!(row.get::<_, String>(0), legacy_key);
    assert!(row.get::<_, bool>(1));
}

#[tokio::test]
async fn stored_session_hash_cannot_be_used_as_cookie() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let session_key = login(&db, account.user_id).await;
    let stored_hash = sha256_hex(&session_key);
    let app = TestApp::new(&db).with_session(&stored_hash);

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn request_with_expired_session_is_not_authenticated() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let session_key = login(&db, account.user_id).await;
    execute(
        &db,
        "UPDATE user_sessions_session SET expire_date = now() - interval '1 second'",
        &[],
    )
    .await;
    let app = TestApp::new(&db).with_session(&session_key);

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn request_with_anonymous_session_is_not_authenticated() {
    let db = TestDb::new().await;
    let session_key = "anonymoussession12345";
    let session_key_hash = sha256_hex(session_key);
    execute(
        &db,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity)
         VALUES ($1, '', now() + interval '1 day', now())",
        &[&session_key_hash],
    )
    .await;
    let app = TestApp::new(&db).with_session(session_key);

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

async fn minutes_since_use_after_request(minutes: i32) -> i32 {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let session_key = login(&db, account.user_id).await;
    let bob = create_user(&db, "bob@example.com").await;
    let other_key = login(&db, bob).await;
    execute(
        &db,
        "UPDATE user_sessions_session SET last_activity = now() - make_interval(mins => $1)",
        &[&minutes],
    )
    .await;
    let app = TestApp::new(&db).with_session(&session_key);

    assert_eq!(app.get(URI).await.status, StatusCode::OK);

    let minutes_since_use = async |key: &str| -> i32 {
        let key_hash = sha256_hex(key);
        query_one(
            &db,
            "SELECT floor(extract(epoch FROM now() - last_activity) / 60)::int
             FROM user_sessions_session WHERE session_key = $1",
            &[&key_hash],
        )
        .await
        .get(0)
    };
    assert_eq!(minutes_since_use(&other_key).await, minutes);
    minutes_since_use(&session_key).await
}

#[tokio::test]
async fn request_updates_when_session_was_last_used() {
    assert_eq!(minutes_since_use_after_request(61).await, 0);
}

#[tokio::test]
async fn request_within_an_hour_does_not_update_last_used() {
    assert_eq!(minutes_since_use_after_request(50).await, 50);
}

#[test]
fn sentry_before_send_redacts_cookies_and_auth() {
    let mut options = sentry::ClientOptions::new()
        .send_default_pii(true)
        .traces_sample_rate(1.0);
    options.before_send = Some(Arc::new(recipeyak::redact_sentry_event));

    let envelopes = sentry::test::with_captured_envelopes_options(
        || {
            let mut request = sentry::protocol::Request {
                url: Some(
                    "https://recipeyak.com/t/12/ical/supersecreticalkey/schedule.ics"
                        .parse()
                        .unwrap(),
                ),
                cookies: Some("sessionid=supersecret".to_owned()),
                ..Default::default()
            };
            request
                .headers
                .insert("Cookie".to_owned(), "sessionid=supersecret".to_owned());
            request
                .headers
                .insert("authorization".to_owned(), "Bearer topsecret".to_owned());
            request.headers.insert(
                "referer".to_owned(),
                "https://recipeyak.com/t/12/ical/supersecreticalkey/calendar/3/schedule.ics"
                    .to_owned(),
            );
            request
                .headers
                .insert("user-agent".to_owned(), "test-agent".to_owned());
            sentry::capture_event(sentry::protocol::Event {
                request: Some(request),
                ..Default::default()
            });
        },
        options,
    );

    let events: Vec<_> = envelopes
        .iter()
        .flat_map(|envelope| envelope.items())
        .filter_map(|item| match item {
            EnvelopeItem::Event(event) => Some(event),
            EnvelopeItem::SessionUpdate(_)
            | EnvelopeItem::SessionAggregates(_)
            | EnvelopeItem::Transaction(_)
            | EnvelopeItem::Attachment(_)
            | EnvelopeItem::MonitorCheckIn(_) => None,
            _ => None,
        })
        .collect();
    assert_eq!(events.len(), 1);
    let request = events[0].request.as_ref().unwrap();
    assert_eq!(
        request.url.as_ref().map(|u| u.as_str()),
        Some("https://recipeyak.com/t/12/ical/REDACTED/schedule.ics")
    );
    assert_eq!(request.cookies.as_deref(), Some("[Filtered]"));
    assert_eq!(
        request.headers.get("Cookie").map(String::as_str),
        Some("[Filtered]")
    );
    assert_eq!(
        request.headers.get("authorization").map(String::as_str),
        Some("[Filtered]")
    );
    assert_eq!(
        request.headers.get("referer").map(String::as_str),
        Some("https://recipeyak.com/t/12/ical/REDACTED/calendar/3/schedule.ics")
    );
    assert_eq!(
        request.headers.get("user-agent").map(String::as_str),
        Some("test-agent")
    );
}

#[test]
fn sentry_http_layer_does_not_leak_cookies_or_auth_in_transactions() {
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let db = runtime.block_on(TestDb::new());
    let account = runtime.block_on(create_account(&db, "alice@example.com"));
    let session_key = runtime.block_on(login(&db, account.user_id));
    let ical_secret = "supersecreticalkey1234567890";

    let mut options = sentry::ClientOptions::new()
        .send_default_pii(true)
        .traces_sample_rate(1.0);
    options.before_send = Some(Arc::new(recipeyak::redact_sentry_event));

    let envelopes = sentry::test::with_captured_envelopes_options(
        || {
            runtime.block_on(async {
                let app = TestApp::new(&db)
                    .with_session(&session_key)
                    .with_header("authorization", "Bearer topsecret");
                let response = app.get("/api/v1/user/").await;
                assert_eq!(response.status, StatusCode::OK);
                let ical_response = app
                    .get(&format!(
                        "/t/{}/ical/{ical_secret}/schedule.ics",
                        account.team_id
                    ))
                    .await;
                assert_eq!(ical_response.status, StatusCode::NOT_FOUND);
            });
        },
        options,
    );

    let has_transaction = envelopes
        .iter()
        .flat_map(|envelope| envelope.items())
        .any(|item| matches!(item, EnvelopeItem::Transaction(_)));
    assert!(has_transaction, "expected a captured sentry transaction");
    for envelope in envelopes {
        let mut raw = Vec::new();
        envelope.to_writer(&mut raw).unwrap();
        let serialized = String::from_utf8_lossy(&raw);
        assert!(
            !serialized.contains(&session_key),
            "session key leaked to sentry: {serialized}"
        );
        assert!(
            !serialized.contains("topsecret"),
            "authorization header leaked to sentry: {serialized}"
        );
        assert!(
            !serialized.contains(ical_secret),
            "ical secret leaked to sentry: {serialized}"
        );
    }
}
