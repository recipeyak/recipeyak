//! Port of `recipeyak.api.user_password_update_view`.
//!
//! POST /api/v1/auth/password/change/

use axum::extract::State;
use axum_extra::extract::CookieJar;
use cornucopia::queries::auth::credentials_by_id;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::set_password;
use crate::AppState;
use crate::auth::password::{self, Verified};
use crate::auth::session::Client;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Json;
use crate::extract::user::User;

const MAX_LENGTH: usize = 128;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserPasswordUpdateParams {
    old_password: String,
    new_password1: String,
    new_password2: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserPasswordUpdateResponse {
    detail: &'static str,
}

/// Logs the user out everywhere else.
#[utoipa::path(
    post,
    path = "/api/v1/auth/password/change/",
    operation_id = "UserPasswordUpdate",
    request_body = UserPasswordUpdateParams,
    responses((status = 200, description = "Successful response.", body = UserPasswordUpdateResponse)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    client: Client,
    Json(params): Json<UserPasswordUpdateParams>,
) -> Result<(CookieJar, Json<UserPasswordUpdateResponse>), ApiError> {
    let passwords = [
        &params.old_password,
        &params.new_password1,
        &params.new_password2,
    ];
    if passwords.iter().any(|p| p.chars().count() > MAX_LENGTH) {
        return Err(ApiError::validation(
            "Passwords should have at most 128 characters",
        ));
    }
    // Checked out only around queries, as hashing is slow.
    let credentials = {
        let db = state.pool.get().await?;
        credentials_by_id()
            .bind(&db, &user.id)
            .opt()
            .await?
            .or_not_found()?
    };
    let incorrect =
        || ApiError::bad_request("invalid_password", "incorrect current password provided");
    let verified = password::verify(&params.old_password, Some(&credentials.password)).await?;
    if verified == Verified::Incorrect {
        return Err(incorrect());
    }
    if params.new_password1 != params.new_password2 {
        return Err(ApiError::bad_request(
            "mismatched_passwords",
            "passwords do not match",
        ));
    }
    if password::is_too_short(&params.new_password1) {
        return Err(ApiError::bad_request(
            "password_too_short",
            password::TOO_SHORT,
        ));
    }

    let jar = set_password(&state, client, &credentials, &params.new_password1, false)
        .await?
        .ok_or_else(incorrect)?;
    Ok((
        jar,
        Json(UserPasswordUpdateResponse {
            detail: "New password has been saved.",
        }),
    ))
}
