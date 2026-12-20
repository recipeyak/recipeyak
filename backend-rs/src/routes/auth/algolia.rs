//! Port of `recipeyak.api.algolia_retrieve_view`: a search key that only
//! finds the user's team's recipes, for the UI to query Algolia with.
//!
//! GET /api/v1/auth/algolia/

use axum::extract::State;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use serde::Serialize;
use sha2::Sha256;
use url::form_urlencoded;
use utoipa::ToSchema;

use crate::AppState;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::team::Team;

#[derive(Serialize, ToSchema)]
pub struct AlgoliaKey {
    app_id: String,
    api_key: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/auth/algolia/",
    operation_id = "AlgoliaRetrieve",
    responses((status = 200, description = "Successful response.", body = AlgoliaKey)),
)]
pub async fn retrieve_view(
    State(state): State<AppState>,
    team: Team,
) -> Result<Json<AlgoliaKey>, ApiError> {
    let valid_until = (Utc::now() + Duration::hours(1)).timestamp();
    let api_key = secured_api_key(&state.config.algolia_search_api_key, team.id, valid_until)?;
    Ok(Json(AlgoliaKey {
        app_id: state.config.algolia_application_id.clone(),
        api_key,
    }))
}

/// `SearchClient.generate_secured_api_key`: the hex HMAC of the
/// restrictions' query string, followed by the query string, base64ed.
/// https://www.algolia.com/doc/api-reference/api-methods/generate-secured-api-key/
fn secured_api_key(parent_key: &str, team_id: i32, valid_until: i64) -> Result<String, ApiError> {
    // Sorted by key, and spaces as %20, like `QueryParametersSerializer`.
    let query = form_urlencoded::Serializer::new(String::new())
        .append_pair("filters", &format!("team_id:{team_id}"))
        .append_pair("validUntil", &valid_until.to_string())
        .finish()
        .replace('+', "%20");
    let mut mac = Hmac::<Sha256>::new_from_slice(parent_key.as_bytes())
        .map_err(|err| ApiError::internal(err.to_string()))?;
    mac.update(query.as_bytes());
    let hex: String = mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(STANDARD.encode(format!("{hex}{query}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value from `algoliasearch`'s `generate_secured_api_key`.
    #[test]
    fn matches_algoliasearch_python() {
        assert_eq!(
            secured_api_key("searchkey", 12, 1700003600).unwrap(),
            "MjEzNDBlOTkwOGFjZGIwNjkyZTk5ZDEwNDI1MjhjYjI0ODE0ZTExMmRmY2QxOGM0YTFlY2JkNjNkYjlhYTVlMWZpbHRlcnM9dGVhbV9pZCUzQTEyJnZhbGlkVW50aWw9MTcwMDAwMzYwMA=="
        );
    }
}
