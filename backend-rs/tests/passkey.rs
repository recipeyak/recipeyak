mod common;

use aws_lc_rs::digest::{SHA256, digest};
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_ASN1_SIGNING, EcdsaKeyPair, KeyPair};
use axum::http::StatusCode;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use common::{
    Setup, TURNSTILE_TOKEN, TestApp, TestDb, TestResponse, count, execute, login, query_one, setup,
};
use serde_json::{Value, json};

const USER_PRESENT_AND_VERIFIED: u8 = 0x05;
const USER_PRESENT: u8 = 0x01;
const ATTESTED: u8 = 0x40;

struct Authenticator {
    key: EcdsaKeyPair,
    credential_id: Vec<u8>,
    user_handle: String,
    origin: &'static str,
    flags: u8,
    counter: u32,
}

fn encode(bytes: impl AsRef<[u8]>) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

impl Authenticator {
    fn new() -> Self {
        Self {
            key: EcdsaKeyPair::generate(&ECDSA_P256_SHA256_ASN1_SIGNING).unwrap(),
            credential_id: rand::random::<[u8; 16]>().to_vec(),
            user_handle: String::new(),
            origin: "https://recipeyak.com",
            flags: USER_PRESENT_AND_VERIFIED,
            counter: 1,
        }
    }

    fn client_data(&self, kind: &str, options: &Value) -> Vec<u8> {
        json!({
            "type": kind,
            "challenge": options["challenge"],
            "origin": self.origin,
            "crossOrigin": false,
        })
        .to_string()
        .into_bytes()
    }

    fn authenticator_data(&self, flags: u8) -> Vec<u8> {
        let mut data = digest(&SHA256, b"recipeyak.com").as_ref().to_vec();
        data.push(flags);
        data.extend(self.counter.to_be_bytes());
        data
    }

    fn create(&mut self, start: &Value) -> Value {
        let options = &start["options"];
        self.user_handle = options["user"]["id"].as_str().unwrap().to_owned();

        let mut data = self.authenticator_data(self.flags | ATTESTED);
        data.extend([0; 16]);
        data.extend((self.credential_id.len() as u16).to_be_bytes());
        data.extend(&self.credential_id);
        let point = self.key.public_key().as_ref();
        data.extend([0xa5, 0x01, 0x02, 0x03, 0x26, 0x20, 0x01, 0x21, 0x58, 0x20]);
        data.extend(&point[1..33]);
        data.extend([0x22, 0x58, 0x20]);
        data.extend(&point[33..65]);

        let mut attestation = b"\xa3\x63fmt\x64none\x67attStmt\xa0\x68authData\x58".to_vec();
        attestation.push(data.len().try_into().unwrap());
        attestation.extend(data);
        json!({
            "ceremony_id": start["ceremony_id"],
            "credential": {
                "id": encode(&self.credential_id),
                "rawId": encode(&self.credential_id),
                "type": "public-key",
                "clientExtensionResults": {},
                "response": {
                    "attestationObject": encode(attestation),
                    "clientDataJSON": encode(self.client_data("webauthn.create", options)),
                    "transports": ["internal", "hybrid"],
                },
            },
        })
    }

    fn get(&mut self, start: &Value) -> Value {
        self.counter += 1;
        let client_data = self.client_data("webauthn.get", &start["options"]);
        let data = self.authenticator_data(self.flags);
        let mut message = data.clone();
        message.extend(digest(&SHA256, &client_data).as_ref());
        let signature = self.key.sign(&SystemRandom::new(), &message).unwrap();
        json!({
            "ceremony_id": start["ceremony_id"],
            "credential": {
                "id": encode(&self.credential_id),
                "rawId": encode(&self.credential_id),
                "type": "public-key",
                "clientExtensionResults": {},
                "response": {
                    "authenticatorData": encode(data),
                    "clientDataJSON": encode(client_data),
                    "signature": encode(signature),
                    "userHandle": self.user_handle,
                },
            },
        })
    }
}

async fn start_login(app: &TestApp) -> Value {
    let response = app
        .post("/api/v1/auth/passkey/login/start/", json!({}))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    response.json()
}

async fn finish_login(app: &TestApp, body: Value) -> TestResponse {
    app.post("/api/v1/auth/passkey/login/", body).await
}

async fn log_in(app: &TestApp, authenticator: &mut Authenticator) -> TestResponse {
    let start = start_login(app).await;
    finish_login(app, authenticator.get(&start)).await
}

async fn start_signup(app: &TestApp, email: &str) -> TestResponse {
    let body = json!({"email": email, "turnstile_token": TURNSTILE_TOKEN});
    app.post("/api/v1/auth/passkey/registration/start/", body)
        .await
}

async fn finish_signup(app: &TestApp, body: Value) -> TestResponse {
    app.post("/api/v1/auth/passkey/registration/", body).await
}

async fn add_passkey(app: &TestApp) -> Authenticator {
    let mut authenticator = Authenticator::new();
    let start = app.post("/api/v1/passkeys/start/", json!({})).await.json();
    let response = app
        .post("/api/v1/passkeys/", authenticator.create(&start))
        .await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    authenticator
}

#[track_caller]
fn assert_error(response: &TestResponse, code: &str) {
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], code);
}

#[tokio::test]
async fn signs_up_then_logs_in() {
    let db = TestDb::new().await;
    let app = TestApp::new(&db);
    let mut authenticator = Authenticator::new();

    let start = start_signup(&app, "new@example.com").await.json();
    let options = &start["options"];
    assert_eq!(options["rp"]["id"], "recipeyak.com");
    assert_eq!(options["user"]["name"], "new@example.com");
    assert_eq!(options["authenticatorSelection"]["residentKey"], "required");
    assert_eq!(count(&db, "SELECT count(*) FROM core_myuser", &[]).await, 0);

    let response = finish_signup(&app, authenticator.create(&start)).await;
    assert_eq!(response.status, StatusCode::OK);
    let user = app
        .with_session_from(&response)
        .get("/api/v1/user/")
        .await
        .json();
    assert_eq!(response.json(), json!({"user": user}));
    assert_eq!(user["email"], "new@example.com");
    let teams = app
        .with_session_from(&response)
        .get("/api/v1/t/")
        .await
        .json();
    assert_eq!(teams[0]["name"], "Personal");

    let response = log_in(&app, &mut authenticator).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json(), json!({"user": user}));
    let app = app.with_session_from(&response);
    assert_eq!(app.get("/api/v1/user/").await.json(), user);

    let password = json!({"email": "new@example.com", "password": "password123"});
    let response = app.post("/api/v1/auth/login/", password).await;
    assert_error(&response, "invalid_credentials");
}

#[tokio::test]
async fn rejects_invalid_signup() {
    let Setup { db, app, .. } = setup().await;
    let url = "/api/v1/auth/passkey/registration/start/";

    for (email, token, code) in [
        ("ALICE@example.com", TURNSTILE_TOKEN, "validation_error"),
        ("not an email", TURNSTILE_TOKEN, "validation_error"),
        ("new@example.com", "bad", "captcha_failed"),
    ] {
        let body = json!({"email": email, "turnstile_token": token});
        assert_error(&app.post(url, body).await, code);
    }

    let first = start_signup(&app, "new@example.com").await.json();
    let second = start_signup(&app, "new@example.com").await.json();
    let created = finish_signup(&app, Authenticator::new().create(&first)).await;
    assert_eq!(created.status, StatusCode::OK);
    let taken = finish_signup(&app, Authenticator::new().create(&second)).await;
    assert_error(&taken, "validation_error");
    assert_eq!(count(&db, "SELECT count(*) FROM core_myuser", &[]).await, 2);
    assert_eq!(count(&db, "SELECT count(*) FROM passkey", &[]).await, 1);
}

#[tokio::test]
async fn rejects_invalid_logins() {
    let Setup { db, app, .. } = setup().await;
    let mut authenticator = add_passkey(&app).await;
    let app = TestApp::new(&db);

    let start = start_login(&app).await;
    let body = authenticator.get(&start);
    let response = finish_login(&app, body.clone()).await;
    assert_eq!(response.status, StatusCode::OK);
    assert_error(&finish_login(&app, body).await, "passkey_expired");

    let start = start_login(&app).await;
    execute(&db, "UPDATE passkey_ceremony SET expires = now()", &[]).await;
    let response = finish_login(&app, authenticator.get(&start)).await;
    assert_error(&response, "passkey_expired");

    let start = start_login(&app).await;
    let mut other = start_login(&app).await;
    other["ceremony_id"] = start["ceremony_id"].clone();
    let response = finish_login(&app, authenticator.get(&other)).await;
    assert_error(&response, "invalid_passkey");

    authenticator.origin = "https://evil.example";
    assert_error(&log_in(&app, &mut authenticator).await, "invalid_passkey");
    authenticator.origin = "https://recipeyak.com";

    authenticator.flags = USER_PRESENT;
    assert_error(&log_in(&app, &mut authenticator).await, "invalid_passkey");
    authenticator.flags = USER_PRESENT_AND_VERIFIED;

    let mut forged = Authenticator::new();
    forged.credential_id = authenticator.credential_id.clone();
    forged.user_handle = authenticator.user_handle.clone();
    forged.counter = 100;
    assert_error(&log_in(&app, &mut forged).await, "invalid_passkey");

    let signup = start_signup(&app, "new@example.com").await.json();
    let response = finish_login(&app, authenticator.get(&signup)).await;
    assert_error(&response, "passkey_expired");

    let response = log_in(&app, &mut authenticator).await;
    assert_eq!(response.status, StatusCode::OK);
}

#[tokio::test]
async fn adds_lists_and_deletes_passkeys() {
    let Setup { db, app, .. } = setup().await;
    let app = app.with_header(
        "user-agent",
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36",
    );
    let mut first = add_passkey(&app).await;
    let second = add_passkey(&app).await;
    assert_eq!(first.user_handle, second.user_handle);
    let start = app.post("/api/v1/passkeys/start/", json!({})).await.json();
    let excluded = start["options"]["excludeCredentials"].as_array().unwrap();
    assert_eq!(excluded.len(), 2);

    let response = log_in(&TestApp::new(&db), &mut first).await;
    assert_eq!(response.status, StatusCode::OK);
    let passkeys = app.get("/api/v1/passkeys/").await.json();
    assert_eq!(passkeys.as_array().unwrap().len(), 2);
    assert_eq!(passkeys[0]["last_used"], Value::Null);
    assert!(passkeys[1]["last_used"].is_string());
    assert_eq!(
        passkeys[1]["device"],
        json!({"kind": "desktop", "os": "macOS", "browser": "Chrome"})
    );

    let url = format!("/api/v1/passkeys/{}/", passkeys[1]["id"]);
    let other_user = common::create_user(&db, "bob@example.com").await;
    let other = app.with_session(&login(&db, other_user).await);
    assert_eq!(other.get("/api/v1/passkeys/").await.json(), json!([]));
    assert_eq!(other.delete(&url).await.status, StatusCode::NOT_FOUND);
    let response = other
        .post("/api/v1/passkeys/", Authenticator::new().create(&start))
        .await;
    assert_error(&response, "passkey_expired");

    assert_eq!(app.delete(&url).await.status, StatusCode::NO_CONTENT);
    let response = log_in(&TestApp::new(&db), &mut first).await;
    assert_error(&response, "unknown_passkey");
}

#[tokio::test]
async fn requires_login_to_manage_passkeys() {
    let Setup { db, .. } = setup().await;
    let app = TestApp::new(&db);
    let responses = [
        app.get("/api/v1/passkeys/").await,
        app.post("/api/v1/passkeys/start/", json!({})).await,
        app.delete("/api/v1/passkeys/1/").await,
    ];
    for response in responses {
        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }
}

#[tokio::test]
async fn resetting_password_removes_passkeys() {
    let Setup { db, app, account } = setup().await;
    let mut authenticator = add_passkey(&app).await;
    execute(
        &db,
        "INSERT INTO password_reset_token (token_hash, user_id, email, expires)
         VALUES (sha256('token'), $1, 'alice@example.com', now() + interval '1 day')",
        &[&account.user_id],
    )
    .await;

    let response = app
        .post(
            "/api/v1/auth/password/reset/confirm/",
            json!({
                "uid": encode(account.user_id.to_string()),
                "token": "token",
                "new_password1": "new password",
                "new_password2": "new password",
            }),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let response = log_in(&TestApp::new(&db), &mut authenticator).await;
    assert_error(&response, "unknown_passkey");
    let row = query_one(&db, "SELECT count(*) FROM passkey", &[]).await;
    assert_eq!(row.get::<_, i64>(0), 0);
}

#[tokio::test]
async fn sets_first_password_and_keeps_passkeys() {
    let db = TestDb::new().await;
    let app = TestApp::new(&db);
    let mut authenticator = Authenticator::new();
    let start = start_signup(&app, "new@example.com").await.json();
    let signup = finish_signup(&app, authenticator.create(&start)).await;
    assert_eq!(signup.json()["user"]["has_password"], false);
    let other_device = app.with_session_from(&log_in(&app, &mut authenticator).await);
    let app = app.with_session_from(&signup);
    let url = "/api/v1/auth/password/set/";
    let body = |first: &str, second: &str| json!({"new_password1": first, "new_password2": second});
    let long = "a".repeat(129);

    for (first, second, code) in [
        ("new password", "other password", "mismatched_passwords"),
        ("short", "short", "password_too_short"),
        (&long, &long, "validation_error"),
    ] {
        assert_error(&app.post(url, body(first, second)).await, code);
    }
    let anonymous = TestApp::new(&db);
    let response = anonymous
        .post(url, body("new password", "new password"))
        .await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);

    let response = app.post(url, body("new password", "new password")).await;
    assert_eq!(response.status, StatusCode::OK);
    let app = app.with_session_from(&response);
    let user = app.get("/api/v1/user/").await.json();
    assert_eq!(user["has_password"], true);
    let response = other_device.get("/api/v1/user/").await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);

    let response = app.post(url, body("hijacked it", "hijacked it")).await;
    assert_error(&response, "password_already_set");
    let password = json!({"email": "new@example.com", "password": "new password"});
    let response = anonymous.post("/api/v1/auth/login/", password).await;
    assert_eq!(response.status, StatusCode::OK);
    let response = log_in(&anonymous, &mut authenticator).await;
    assert_eq!(response.status, StatusCode::OK);
}
