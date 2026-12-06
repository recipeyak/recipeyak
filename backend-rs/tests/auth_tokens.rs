//! GET /api/v1/auth/ably/ and /api/v1/auth/algolia/

mod common;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use common::{Setup, create_account, execute, setup};
use hmac::{Hmac, Mac};
use serde_json::json;
use sha2::Sha256;

#[tokio::test]
async fn ably_token_request_covers_active_teams() {
    let Setup { db, account, app } = setup().await;
    // a pending invite to bob's team doesn't count
    let bob = create_account(&db, "bob@example.com").await;
    execute(
        &db,
        "INSERT INTO core_membership (team_id, user_id, level, is_active, calendar_sync_enabled, calendar_secret_key, created, modified)
         VALUES ($1, $2, 'contributor', false, false, 'x', now(), now())",
        &[&bob.team_id, &account.user_id],
    )
    .await;

    let body = app.get("/api/v1/auth/ably/").await.json();

    assert_eq!(body["keyName"], "app.key");
    assert_eq!(body["clientId"], account.user_id.to_string());
    assert_eq!(body["ttl"], json!(null));
    let capability = format!(
        r#"{{"team:{}:*": ["presence", "subscribe"]}}"#,
        account.team_id
    );
    assert_eq!(body["capability"], capability);
    // signed with the key's secret, like Ably checks it
    let sign_text = format!(
        "app.key\n\n{capability}\n{}\n{}\n{}\n",
        account.user_id,
        body["timestamp"],
        body["nonce"].as_str().unwrap()
    );
    let mut mac = Hmac::<Sha256>::new_from_slice(b"secret").unwrap();
    mac.update(sign_text.as_bytes());
    assert_eq!(body["mac"], STANDARD.encode(mac.finalize().into_bytes()));
}

#[tokio::test]
async fn algolia_key_is_restricted_to_the_team() {
    let Setup { account, app, .. } = setup().await;

    let body = app.get("/api/v1/auth/algolia/").await.json();

    assert_eq!(body["app_id"], "APPID");
    let key =
        String::from_utf8(STANDARD.decode(body["api_key"].as_str().unwrap()).unwrap()).unwrap();
    let query = &key[64..];
    assert!(
        query.starts_with(&format!(
            "filters=team_id%3A{}&validUntil=",
            account.team_id
        )),
        "{query}"
    );
}
