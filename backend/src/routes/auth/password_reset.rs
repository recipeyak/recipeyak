//! Ports of `recipeyak.api.user_password_reset_view` and
//! `user_password_reset_confirm_view`.
//!
//! POST /api/v1/auth/password/reset/
//! POST /api/v1/auth/password/reset/confirm/

use axum::extract::State;
use axum_extra::extract::CookieJar;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use cornucopia::client::Params as _;
use cornucopia::queries::auth::{
    InsertResetTokenParams, IsResetTokenValidParams, credentials_by_email, credentials_by_id,
    insert_reset_token, is_reset_token_valid,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::set_password;
use crate::AppState;
use crate::auth::password;
use crate::auth::session::Client;
use crate::error::ApiError;
use crate::extract::Json;
use crate::random::random_string;
use crate::routes::user::CurrentUser;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserPasswordResetParams {
    email: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserPasswordResetResponse {
    detail: &'static str,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserPasswordResetConfirmParams {
    uid: String,
    token: String,
    new_password1: String,
    new_password2: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/password/reset/",
    operation_id = "UserPasswordReset",
    request_body = UserPasswordResetParams,
    responses((status = 200, description = "Successful response.", body = UserPasswordResetResponse)),
)]
pub async fn reset_view(
    State(state): State<AppState>,
    Json(UserPasswordResetParams { email }): Json<UserPasswordResetParams>,
) -> Result<Json<UserPasswordResetResponse>, ApiError> {
    let token = random_string(32);
    let user = {
        let db = state.pool.get().await?;
        let user = credentials_by_email()
            .bind(&db, &email)
            .opt()
            .await?
            .ok_or_else(|| ApiError::bad_request("email_not_found", "email not found"))?;
        insert_reset_token()
            .params(
                &db,
                &InsertResetTokenParams {
                    token: &token,
                    user_id: user.id,
                    email: &user.email,
                },
            )
            .await?;
        user
    };
    let uid = URL_SAFE_NO_PAD.encode(user.id.to_string());
    let body = format!(
        "\
You're receiving this email because you requested a password reset for your user account at https://recipeyak.com.

Please go to the following page and choose a new password:
    https://recipeyak.com/password-reset/confirm/{uid}/{token}
"
    );
    state
        .mailer
        .send(user.email.parse()?, "Password reset for RecipeYak", body)
        .await?;

    Ok(Json(UserPasswordResetResponse {
        detail: "email sent",
    }))
}

/// Logs the user out everywhere else.
#[utoipa::path(
    post,
    path = "/api/v1/auth/password/reset/confirm/",
    operation_id = "UserPasswordResetConfirm",
    request_body = UserPasswordResetConfirmParams,
    responses((status = 200, description = "Successful response.", body = CurrentUser)),
)]
pub async fn confirm_view(
    State(state): State<AppState>,
    client: Client,
    Json(params): Json<UserPasswordResetConfirmParams>,
) -> Result<(CookieJar, Json<CurrentUser>), ApiError> {
    // Checked out only around queries, as hashing is slow.
    let user = match decode_uid(&params.uid) {
        Some(id) => {
            let db = state.pool.get().await?;
            credentials_by_id().bind(&db, &id).opt().await?
        }
        None => None,
    }
    .ok_or_else(|| ApiError::bad_request("invalid_token", "Invalid token. Could not find user."))?;
    let expired = || ApiError::bad_request("invalid_or_expired_token", "Invalid or expired token.");
    let is_valid = {
        let db = state.pool.get().await?;
        is_reset_token_valid()
            .params(
                &db,
                &IsResetTokenValidParams {
                    token: &params.token,
                    user_id: user.id,
                    email: &user.email,
                },
            )
            .one()
            .await?
    };
    if !is_valid {
        return Err(expired());
    }
    if params.new_password1 != params.new_password2 {
        return Err(ApiError::bad_request(
            "passwords_mismatch",
            "Passwords don't match",
        ));
    }
    if password::is_too_short(&params.new_password1) {
        return Err(ApiError::bad_request(
            "password_too_short",
            password::TOO_SHORT,
        ));
    }

    let jar = set_password(&state, client, &user, &params.new_password1)
        .await?
        // Another request used the token since we checked.
        .ok_or_else(expired)?;

    let db = state.pool.get().await?;
    let user = CurrentUser::load(&db, &state.config.storage_url, user.id).await?;
    Ok((jar, Json(user)))
}

fn decode_uid(uid: &str) -> Option<i32> {
    let id = URL_SAFE_NO_PAD.decode(uid).ok()?;
    std::str::from_utf8(&id).ok()?.parse().ok()
}
