//! Port of `recipeyak.api.ably_retrieve_view`: a token request the UI
//! exchanges with Ably to subscribe to its teams' channels.
//!
//! GET /api/v1/auth/ably/
//!
//! The request is signed locally, like `ably.rest.auth.create_token_request`
//! with no `ttl`, so Ably uses its default.

use std::collections::BTreeMap;

use axum::extract::State;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::Utc;
use cornucopia::queries::team::active_team_ids;
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::Sha256;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;

/// `TokenRequest.to_dict`
#[derive(Serialize, Debug, PartialEq, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TokenRequest {
    key_name: String,
    client_id: String,
    // Ably's default when null.
    #[schema(required)]
    ttl: Option<i64>,
    nonce: String,
    capability: String,
    timestamp: i64,
    mac: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/ably/",
    operation_id = "AblyRetrieve",
    responses((status = 200, description = "Successful response.", body = TokenRequest)),
)]
pub async fn retrieve_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
) -> Result<Json<TokenRequest>, ApiError> {
    let api_key = state
        .config
        .ably_api_key
        .as_deref()
        .ok_or_else(|| ApiError::internal("RECIPEYAK_RS_ABLY_API_KEY isn't set"))?;
    let team_ids = active_team_ids().bind(&db, &user.id).all().await?;
    // uuid4().hex[:16]
    let nonce = format!("{:016x}", rand::random::<u64>());
    let request = token_request(
        api_key,
        &user.id.to_string(),
        &team_ids,
        Utc::now().timestamp_millis(),
        nonce,
    )?;
    Ok(Json(request))
}

fn token_request(
    api_key: &str,
    client_id: &str,
    team_ids: &[i32],
    timestamp: i64,
    nonce: String,
) -> Result<TokenRequest, ApiError> {
    // Ably API keys are `{key name}:{key secret}`.
    let (key_name, key_secret) = api_key
        .split_once(':')
        .ok_or_else(|| ApiError::internal("invalid RECIPEYAK_RS_ABLY_API_KEY"))?;
    let capability = capability(team_ids);
    // `TokenRequest.sign_request`: each field and a trailing newline, with
    // an empty ttl.
    let sign_text = format!("{key_name}\n\n{capability}\n{client_id}\n{timestamp}\n{nonce}\n");
    let mut mac = Hmac::<Sha256>::new_from_slice(key_secret.as_bytes())
        .map_err(|err| ApiError::internal(err.to_string()))?;
    mac.update(sign_text.as_bytes());
    Ok(TokenRequest {
        key_name: key_name.to_owned(),
        client_id: client_id.to_owned(),
        ttl: None,
        nonce,
        capability,
        timestamp,
        mac: STANDARD.encode(mac.finalize().into_bytes()),
    })
}

/// `str(Capability(...))`: subscribe and presence on each team's channels,
/// as Python's `json.dumps(..., sort_keys=True)` writes it. The exact text
/// is signed, so its spacing and key order matter.
fn capability(team_ids: &[i32]) -> String {
    let channels: BTreeMap<String, ()> = team_ids
        .iter()
        .map(|id| (format!("team:{id}:*"), ()))
        .collect();
    let entries: Vec<String> = channels
        .keys()
        .map(|channel| format!("{channel:?}: [\"presence\", \"subscribe\"]"))
        .collect();
    format!("{{{}}}", entries.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values from `ably`'s `create_token_request` with the same inputs.
    #[test]
    fn matches_ably_python() {
        let request = token_request(
            "appid.keyid:s3cret",
            "42",
            &[1, 12, 3],
            1700000000123,
            "0123456789abcdef".into(),
        )
        .unwrap();
        assert_eq!(
            serde_json::to_string(&request).unwrap(),
            r#"{"keyName":"appid.keyid","clientId":"42","ttl":null,"nonce":"0123456789abcdef","capability":"{\"team:12:*\": [\"presence\", \"subscribe\"], \"team:1:*\": [\"presence\", \"subscribe\"], \"team:3:*\": [\"presence\", \"subscribe\"]}","timestamp":1700000000123,"mac":"8wsa62FZjAxQR7hi/qcEHGX4JCQnMvCJYPof1kbgwcU="}"#
        );

        let request = token_request(
            "appid.keyid:s3cret",
            "42",
            &[],
            1700000000123,
            "0123456789abcdef".into(),
        )
        .unwrap();
        assert_eq!(request.capability, "{}");
        assert_eq!(request.mac, "J5JqY5KfrZPymmoI7QDEydiX1smupQfrnW4nlnKRc7E=");
    }
}
