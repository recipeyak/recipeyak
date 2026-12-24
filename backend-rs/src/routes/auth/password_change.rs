//! Port of `recipeyak.api.user_password_update_view`.
//!
//! POST /api/v1/auth/password/change/
//! POST /api/v1/auth/password/set/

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
    check_lengths(&[
        &params.old_password,
        &params.new_password1,
        &params.new_password2,
    ])?;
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
    check_new_password(&params.new_password1, &params.new_password2)?;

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

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserPasswordSetParams {
    new_password1: String,
    new_password2: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password/set/",
    operation_id = "UserPasswordSet",
    request_body = UserPasswordSetParams,
    responses((status = 200, description = "Successful response.", body = UserPasswordUpdateResponse)),
)]
pub async fn set_view(
    State(state): State<AppState>,
    user: User,
    client: Client,
    Json(params): Json<UserPasswordSetParams>,
) -> Result<(CookieJar, Json<UserPasswordUpdateResponse>), ApiError> {
    check_lengths(&[&params.new_password1, &params.new_password2])?;
    let credentials = {
        let db = state.pool.get().await?;
        credentials_by_id()
            .bind(&db, &user.id)
            .opt()
            .await?
            .or_not_found()?
    };
    let already_set = || {
        ApiError::bad_request(
            "password_already_set",
            "Your account already has a password.",
        )
    };
    if password::is_usable(&credentials.password) {
        return Err(already_set());
    }
    check_new_password(&params.new_password1, &params.new_password2)?;

    let jar = set_password(&state, client, &credentials, &params.new_password1, false)
        .await?
        .ok_or_else(already_set)?;
    Ok((
        jar,
        Json(UserPasswordUpdateResponse {
            detail: "New password has been saved.",
        }),
    ))
}

fn check_lengths(passwords: &[&str]) -> Result<(), ApiError> {
    if passwords.iter().any(|p| p.chars().count() > MAX_LENGTH) {
        return Err(ApiError::validation(
            "Passwords should have at most 128 characters",
        ));
    }
    Ok(())
}

fn check_new_password(password1: &str, password2: &str) -> Result<(), ApiError> {
    if password1 != password2 {
        return Err(ApiError::bad_request(
            "mismatched_passwords",
            "passwords do not match",
        ));
    }
    if password::is_too_short(password1) {
        return Err(ApiError::bad_request(
            "password_too_short",
            password::TOO_SHORT,
        ));
    }
    Ok(())
}
