//! POST /api/v1/auth/login/, logout/, registration/, password/change/,
//! password/reset/ and password/reset/confirm/

use crate::common::{
    Setup, TURNSTILE_TOKEN, TestApp, TestDb, TestResponse, count, create_user, execute, login,
    query_one, setup, sha256_hex,
};
use axum::http::{StatusCode, header};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};

const PASSWORD: &str = "password123";
/// `PASSWORD` hashed by Django with few iterations, so tests are fast.
const PASSWORD_HASH: &str =
    "pbkdf2_sha256$1000$abcdefghijklmnopqrstuv$nuyX4Csb/9VpmpgzHwxdEZjjtr4l9Jw2E/cT3+l8ALU=";

/// Alice's account with `PASSWORD`, and the app logged out.
async fn setup_password() -> Setup {
    let Setup { db, account, .. } = setup().await;
    execute(
        &db,
        "UPDATE core_myuser SET password = $1",
        &[&PASSWORD_HASH],
    )
    .await;
    execute(&db, "DELETE FROM user_sessions_session", &[]).await;
    let app = TestApp::new(&db);
    Setup { db, account, app }
}

async fn log_in(app: &TestApp, password: &str) -> TestResponse {
    app.post(
        "/api/v1/auth/login/",
        json!({"email": "alice@example.com", "password": password}),
    )
    .await
}

async fn is_logged_in(app: &TestApp) -> bool {
    app.get("/api/v1/user/").await.status == StatusCode::OK
}

async fn sessions(db: &TestDb) -> i64 {
    count(db, "SELECT count(*) FROM user_sessions_session", &[]).await
}

#[track_caller]
fn assert_error(response: &TestResponse, code: &str) {
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], code);
}

#[tokio::test]
async fn logs_in_and_out() {
    let Setup { db, account, app } = setup_password().await;
    let app = app
        .with_header("x-forwarded-for", "10.0.0.1, 10.0.0.2")
        .with_header("user-agent", "j person's cool bot");

    let response = app
        .post(
            "/api/v1/auth/login/",
            json!({"email": "ALICE@example.com", "password": PASSWORD}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let cookie = response.headers[header::SET_COOKIE].to_str().unwrap();
    for attribute in [
        "HttpOnly",
        "SameSite=Lax",
        "Secure",
        "Path=/",
        "Max-Age=31536000",
    ] {
        assert!(cookie.contains(attribute), "{attribute}: {cookie}");
    }
    let row = query_one(
        &db,
        "SELECT user_id, host(ip), user_agent, expire_date > now() + interval '364 days', session_key
         FROM user_sessions_session",
        &[],
    )
    .await;
    assert_eq!(row.get::<_, i32>(0), account.user_id);
    assert_eq!(row.get::<_, String>(1), "10.0.0.1");
    assert_eq!(row.get::<_, String>(2), "j person's cool bot");
    assert!(row.get::<_, bool>(3));
    assert_eq!(
        row.get::<_, String>(4),
        sha256_hex(&response.session_cookie())
    );

    let other_device = app.with_session_from(&log_in(&app, PASSWORD).await);
    let app = app.with_session_from(&response);
    assert_eq!(
        response.json()["user"],
        app.get("/api/v1/user/").await.json()
    );
    let response = app.post("/api/v1/auth/logout/", json!({})).await;
    assert_eq!(
        response.json(),
        json!({"detail": "Successfully logged out."})
    );
    assert_eq!(response.session_cookie(), "");
    assert!(!is_logged_in(&app).await);
    assert!(is_logged_in(&other_device).await);
    let response = app.post("/api/v1/auth/logout/", json!({})).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn rejects_bad_credentials() {
    let Setup { db, app, .. } = setup_password().await;

    assert_error(&log_in(&app, "wrong password").await, "invalid_credentials");
    // Invited, but hasn't signed up.
    execute(&db, "UPDATE core_myuser SET password = '!abc'", &[]).await;
    assert_error(&log_in(&app, PASSWORD).await, "invalid_credentials");
    let unknown = json!({"email": "nobody@example.com", "password": PASSWORD});
    let response = app.post("/api/v1/auth/login/", unknown).await;
    assert_error(&response, "invalid_credentials");
    assert_eq!(
        response.json()["non_field_errors"],
        json!(["invalid email or password"])
    );
    assert_eq!(sessions(&db).await, 0);
}

#[tokio::test]
async fn login_upgrades_old_hash_and_replaces_session() {
    let Setup { db, app, .. } = setup_password().await;
    let first = app.with_session_from(&log_in(&app, PASSWORD).await);

    let row = query_one(&db, "SELECT password FROM core_myuser", &[]).await;
    let upgraded: String = row.get(0);
    assert!(upgraded.starts_with("pbkdf2_sha256$1500000$"), "{upgraded}");

    // Logging in again with the cookie doesn't leave the old session behind.
    let second = first.with_session_from(&log_in(&first, PASSWORD).await);
    assert!(is_logged_in(&second).await);
    assert!(!is_logged_in(&first).await);
    let row = query_one(&db, "SELECT password FROM core_myuser", &[]).await;
    assert_eq!(row.get::<_, String>(0), upgraded);
}

fn signup(email: &str) -> Value {
    json!({
        "email": email,
        "password1": PASSWORD,
        "password2": PASSWORD,
        "turnstile_token": TURNSTILE_TOKEN,
    })
}

#[tokio::test]
async fn signs_up_with_team_and_calendar() {
    let db = TestDb::new().await;
    let app = TestApp::new(&db);

    let response = app
        .post("/api/v1/auth/registration/", signup("new@example.com"))
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let app = app.with_session_from(&response);
    let user = app.get("/api/v1/user/").await.json();
    assert_eq!(response.json(), json!({"user": user}));
    assert_eq!(user["email"], "new@example.com");
    assert_eq!(user["theme_night"], "dark");
    let teams = app.get("/api/v1/t/").await.json();
    assert_eq!(teams[0]["name"], "Personal");
    assert_eq!(teams[0]["id"], user["schedule_team"]);
    let members = app
        .get(&format!("/api/v1/t/{}/members/", teams[0]["id"]))
        .await;
    assert_eq!(members.json()[0]["level"], "admin");
    let calendars = app.get("/api/v1/calendars/").await.json();
    assert!(calendars.to_string().contains("Default"), "{calendars}");
    let response = log_in_as(&app, "new@example.com").await;
    assert_eq!(response.status, StatusCode::OK);
}

async fn log_in_as(app: &TestApp, email: &str) -> TestResponse {
    app.post(
        "/api/v1/auth/login/",
        json!({"email": email, "password": PASSWORD}),
    )
    .await
}

#[tokio::test]
async fn rejects_invalid_signup() {
    let Setup { db, app, .. } = setup_password().await;
    let mut short = signup("new@example.com");
    short["password1"] = json!("short");
    let mut mismatched = signup("new@example.com");
    mismatched["password2"] = json!("password124");
    let mut robot = signup("new@example.com");
    robot["turnstile_token"] = json!("bad");
    let mut existing_robot = signup("Alice@example.com");
    existing_robot["turnstile_token"] = json!("bad");

    for (body, code, message) in [
        (
            signup("Alice@example.com"),
            "validation_error",
            "An email/password account is already associated with Alice@example.com.",
        ),
        (
            short,
            "validation_error",
            "This password is too short. It must contain at least 8 characters.",
        ),
        (
            mismatched,
            "validation_error",
            "The two password fields didn't match.",
        ),
        (
            robot,
            "captcha_failed",
            "Captcha verification failed. Please try again.",
        ),
        (
            existing_robot,
            "captcha_failed",
            "Captcha verification failed. Please try again.",
        ),
    ] {
        let response = app.post("/api/v1/auth/registration/", body).await;
        assert_error(&response, code);
        assert_eq!(response.json()["error"]["message"], message);
    }
    assert_eq!(count(&db, "SELECT count(*) FROM core_myuser", &[]).await, 1);
    assert_eq!(count(&db, "SELECT count(*) FROM core_team", &[]).await, 1);
}

fn change(old: &str, new1: &str, new2: &str) -> Value {
    json!({"old_password": old, "new_password1": new1, "new_password2": new2})
}

#[tokio::test]
async fn changing_password_logs_out_other_sessions() {
    let Setup { db, account, app } = setup_password().await;
    let other_device = app.with_session(&login(&db, account.user_id).await);
    let app = app.with_session_from(&log_in(&app, PASSWORD).await);
    let url = "/api/v1/auth/password/change/";
    let long = "a".repeat(129);

    for (body, code) in [
        (
            change("wrong", "new password", "new password"),
            "invalid_password",
        ),
        (
            change(PASSWORD, "new password", "other password"),
            "mismatched_passwords",
        ),
        (change(PASSWORD, "short", "short"), "password_too_short"),
        (change(PASSWORD, &long, &long), "validation_error"),
    ] {
        assert_error(&app.post(url, body).await, code);
    }
    assert!(is_logged_in(&other_device).await);

    let response = app
        .post(url, change(PASSWORD, "new password", "new password"))
        .await;

    assert_eq!(
        response.json(),
        json!({"detail": "New password has been saved."})
    );
    assert!(is_logged_in(&app.with_session_from(&response)).await);
    assert!(!is_logged_in(&other_device).await);
    assert_eq!(sessions(&db).await, 1);
    assert_error(&log_in(&app, PASSWORD).await, "invalid_credentials");
    assert_eq!(log_in(&app, "new password").await.status, StatusCode::OK);
}

#[tokio::test]
async fn resets_password_with_emailed_link() {
    let Setup { db, account, app } = setup_password().await;
    let other_device = app.with_session(&login(&db, account.user_id).await);

    let response = app
        .post(
            "/api/v1/auth/password/reset/",
            json!({"email": "ALICE@example.com"}),
        )
        .await;

    assert_eq!(response.json(), json!({"detail": "email sent"}));
    let emails = app.emails().await;
    let [email] = &emails[..] else {
        panic!("{emails:?}")
    };
    for header in [
        "From: app@recipeyak.com",
        "To: alice@example.com",
        "Subject: Password reset for RecipeYak",
    ] {
        assert!(email.contains(header), "{header}: {email}");
    }
    // Undo quoted-printable's soft line breaks, if the body has any.
    let email = email.replace("=\r\n", "");
    let (_, path) = email.split_once("/password-reset/confirm/").unwrap();
    let (uid, token) = path
        .split_whitespace()
        .next()
        .unwrap()
        .split_once('/')
        .unwrap();
    let confirm = |uid: &str, token: &str, password2: &str| {
        let body = json!({
            "uid": uid,
            "token": token,
            "new_password1": "new password",
            "new_password2": password2,
        });
        let app = app.clone();
        async move { app.post("/api/v1/auth/password/reset/confirm/", body).await }
    };
    for uid in ["???", "OTk5OTk5"] {
        assert_error(&confirm(uid, token, "new password").await, "invalid_token");
    }
    assert_error(
        &confirm(uid, "abc-def", "new password").await,
        "invalid_or_expired_token",
    );
    assert_error(&confirm(uid, token, "other").await, "passwords_mismatch");
    let short =
        json!({"uid": uid, "token": token, "new_password1": "short", "new_password2": "short"});
    let response = app
        .post("/api/v1/auth/password/reset/confirm/", short)
        .await;
    assert_error(&response, "password_too_short");

    let response = confirm(uid, token, "new password").await;

    assert_eq!(response.status, StatusCode::OK);
    let new_app = app.with_session_from(&response);
    assert_eq!(response.json(), new_app.get("/api/v1/user/").await.json());
    assert!(!is_logged_in(&other_device).await);
    assert_eq!(log_in(&app, "new password").await.status, StatusCode::OK);
    // The link only works once.
    assert_error(
        &confirm(uid, token, "new password").await,
        "invalid_or_expired_token",
    );
}

/// Requests a reset and returns the emailed link's uid and token.
async fn request_reset(app: &TestApp) -> (String, String) {
    app.post(
        "/api/v1/auth/password/reset/",
        json!({"email": "alice@example.com"}),
    )
    .await;
    let email = app.emails().await.pop().unwrap().replace("=\r\n", "");
    let (_, path) = email.split_once("/password-reset/confirm/").unwrap();
    let link = path.split_whitespace().next().unwrap();
    let (uid, token) = link.split_once('/').unwrap();
    (uid.into(), token.into())
}

async fn confirm_reset(app: &TestApp, (uid, token): &(String, String)) -> TestResponse {
    app.post(
        "/api/v1/auth/password/reset/confirm/",
        json!({
            "uid": uid,
            "token": token,
            "new_password1": "new password",
            "new_password2": "new password",
        }),
    )
    .await
}

#[tokio::test]
async fn reset_links_stop_working() {
    for sql in [
        "UPDATE password_reset_token SET expires = now()",
        "UPDATE core_myuser SET email = 'new@example.com'",
    ] {
        let Setup { db, app, .. } = setup_password().await;
        let link = request_reset(&app).await;
        execute(&db, sql, &[]).await;
        let response = confirm_reset(&app, &link).await;
        assert_error(&response, "invalid_or_expired_token");
    }

    let Setup { app, .. } = setup_password().await;
    let link = request_reset(&app).await;
    assert_eq!(log_in(&app, PASSWORD).await.status, StatusCode::OK);
    let response = confirm_reset(&app, &link).await;
    assert_error(&response, "invalid_or_expired_token");
}

#[tokio::test]
async fn reset_link_only_works_for_its_user() {
    let Setup { db, app, .. } = setup_password().await;
    let (_, token) = request_reset(&app).await;
    let bob_id = create_user(&db, "bob@example.com").await;
    let uid = URL_SAFE_NO_PAD.encode(bob_id.to_string());

    let response = confirm_reset(&app, &(uid, token)).await;

    assert_error(&response, "invalid_or_expired_token");
}

#[tokio::test]
async fn requesting_a_reset_deletes_expired_tokens() {
    let Setup { db, app, .. } = setup_password().await;
    request_reset(&app).await;
    execute(&db, "UPDATE password_reset_token SET expires = now()", &[]).await;

    let link = request_reset(&app).await;

    let tokens = count(&db, "SELECT count(*) FROM password_reset_token", &[]).await;
    assert_eq!(tokens, 1);
    assert_eq!(confirm_reset(&app, &link).await.status, StatusCode::OK);
}

#[tokio::test]
async fn reset_for_unknown_email_sends_nothing() {
    let Setup { app, .. } = setup().await;

    let response = app
        .post(
            "/api/v1/auth/password/reset/",
            json!({"email": "nobody@example.com"}),
        )
        .await;

    assert_error(&response, "email_not_found");
    assert!(app.emails().await.is_empty());
}

#[tokio::test]
async fn other_sites_cannot_log_users_in() {
    let Setup { db, app, .. } = setup_password().await;

    for (name, value) in [
        ("sec-fetch-site", "cross-site"),
        ("sec-fetch-site", "same-site"),
        // Browsers without Sec-Fetch-Site.
        ("origin", "https://evil.example"),
        ("origin", "null"),
    ] {
        let response = log_in(&app.with_header(name, value), PASSWORD).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN, "{name}: {value}");
        assert_eq!(response.json()["error"]["code"], "cross_origin_request");
        assert!(!response.headers.contains_key(header::SET_COOKIE));
    }
    assert_eq!(sessions(&db).await, 0);

    for (name, value) in [
        ("sec-fetch-site", "same-origin"),
        ("origin", "https://recipeyak.test"),
    ] {
        let response = log_in(&app.with_header(name, value), PASSWORD).await;
        assert_eq!(response.status, StatusCode::OK, "{name}: {value}");
    }
    // Links from other sites still work.
    let app = app.with_header("sec-fetch-site", "cross-site");
    assert_eq!(app.get("/healthz").await.status, StatusCode::OK);
}

async fn request_email_change(app: &TestApp, email: &str, password: &str) -> TestResponse {
    app.post(
        "/api/v1/auth/email/change/",
        json!({"email": email, "password": password}),
    )
    .await
}

async fn latest_email_change_token(app: &TestApp) -> String {
    let email = app.emails().await.pop().unwrap().replace("=\r\n", "");
    let (_, path) = email.split_once("/email-change/confirm/").unwrap();
    path.split_whitespace().next().unwrap().to_owned()
}

#[tokio::test]
async fn changes_email_after_password_and_email_verification() {
    let Setup { db, account, app } = setup_password().await;
    create_user(&db, "taken@example.com").await;
    let other_device = app.with_session(&login(&db, account.user_id).await);
    let logged_in = app.with_session_from(&log_in(&app, PASSWORD).await);

    let invalid = request_email_change(&logged_in, "not-an-email", PASSWORD).await;
    assert_error(&invalid, "validation_error");
    assert_eq!(
        invalid.json()["error"]["message"],
        "Enter a valid email address."
    );

    for (email, password, code) in [
        ("new@example.com", "wrong password", "invalid_password"),
        ("ALICE@example.com", PASSWORD, "same_email"),
        ("TAKEN@example.com", PASSWORD, "email_in_use"),
    ] {
        let response = request_email_change(&logged_in, email, password).await;
        assert_error(&response, code);
    }
    assert!(logged_in.emails().await.is_empty());

    let response = request_email_change(&logged_in, "  new@example.com  ", PASSWORD).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        logged_in.get("/api/v1/user/").await.json()["email"],
        "alice@example.com"
    );

    let token = latest_email_change_token(&logged_in).await;
    let bad = logged_in
        .post(
            "/api/v1/auth/email/change/confirm/",
            json!({"token": "bad"}),
        )
        .await;
    assert_error(&bad, "invalid_or_expired_token");

    let confirm = logged_in
        .post(
            "/api/v1/auth/email/change/confirm/",
            json!({"token": token}),
        )
        .await;
    assert_eq!(confirm.status, StatusCode::OK);
    let rotated = logged_in.with_session_from(&confirm);
    assert_eq!(
        rotated.get("/api/v1/user/").await.json()["email"],
        "new@example.com"
    );
    assert!(!is_logged_in(&logged_in).await);
    assert!(!is_logged_in(&other_device).await);
    assert_eq!(sessions(&db).await, 1);

    let replay = rotated
        .post(
            "/api/v1/auth/email/change/confirm/",
            json!({"token": token}),
        )
        .await;
    assert_error(&replay, "invalid_or_expired_token");
}

#[tokio::test]
async fn email_change_confirm_handles_unauthenticated_expired_and_duplicate_races() {
    let Setup { db, account, app } = setup_password().await;
    let logged_in = app.with_session_from(&log_in(&app, PASSWORD).await);
    assert_eq!(
        request_email_change(&logged_in, "race@example.com", PASSWORD)
            .await
            .status,
        StatusCode::OK
    );
    let token = latest_email_change_token(&logged_in).await;
    create_user(&db, "race@example.com").await;

    let response = app
        .post(
            "/api/v1/auth/email/change/confirm/",
            json!({"token": token}),
        )
        .await;
    assert_error(&response, "email_in_use");

    assert_eq!(
        request_email_change(&logged_in, "expired@example.com", PASSWORD)
            .await
            .status,
        StatusCode::OK
    );
    let expired_token = latest_email_change_token(&logged_in).await;
    execute(&db, "UPDATE email_change_token SET expires = now()", &[]).await;
    let response = app
        .post(
            "/api/v1/auth/email/change/confirm/",
            json!({"token": expired_token}),
        )
        .await;
    assert_error(&response, "invalid_or_expired_token");

    assert_eq!(
        request_email_change(&logged_in, "otherbrowser@example.com", PASSWORD)
            .await
            .status,
        StatusCode::OK
    );
    let token = latest_email_change_token(&logged_in).await;
    let confirm = app
        .post(
            "/api/v1/auth/email/change/confirm/",
            json!({"token": token}),
        )
        .await;
    assert_eq!(confirm.status, StatusCode::OK);
    assert!(!confirm.headers.contains_key(header::SET_COOKIE));
    assert!(!is_logged_in(&logged_in).await);
    assert_eq!(sessions(&db).await, 0);
    let row = query_one(
        &db,
        "SELECT email::text FROM core_myuser WHERE id = $1",
        &[&account.user_id],
    )
    .await;
    assert_eq!(row.get::<_, String>(0), "otherbrowser@example.com");
}
