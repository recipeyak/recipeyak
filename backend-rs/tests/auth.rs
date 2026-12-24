//! Authenticating requests with the session cookie, exercised through
//! an endpoint that requires a user.

mod common;

use axum::http::StatusCode;
use common::{TestApp, TestDb, create_account, create_user, execute, login, query_one};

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
    execute(
        &db,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity)
         VALUES ($1, '', now() + interval '1 day', now())",
        &[&session_key],
    )
    .await;
    let app = TestApp::new(&db).with_session(session_key);

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

/// Makes a request with a session last used `minutes` ago, and returns how
/// many minutes ago the session was last used afterwards.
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
        query_one(
            &db,
            "SELECT floor(extract(epoch FROM now() - last_activity) / 60)::int
             FROM user_sessions_session WHERE session_key = $1",
            &[&key],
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
