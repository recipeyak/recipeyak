use axum::extract::State;
use axum_extra::extract::CookieJar;
use cornucopia::client::Params as _;
use cornucopia::queries::auth::{
    UpdateEmailParams, credentials_by_id, delete_reset_tokens, update_email,
};
use cornucopia::queries::session::delete_user_sessions;
use lettre::Address;
use serde::Deserialize;
use tokio_postgres::error::SqlState;
use utoipa::ToSchema;

use crate::AppState;
use crate::auth::password::{self, Verified};
use crate::auth::session::Client;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Json;
use crate::extract::user::User;
use crate::routes::user::CurrentUser;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserEmailChangeParams {
    email: String,
    password: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/email/change/",
    operation_id = "UserEmailChange",
    request_body = UserEmailChangeParams,
    responses((status = 200, description = "Successful response.", body = CurrentUser)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    client: Client,
    Json(params): Json<UserEmailChangeParams>,
) -> Result<(CookieJar, Json<CurrentUser>), ApiError> {
    let email: Address = params
        .email
        .trim()
        .parse()
        .map_err(|_| ApiError::validation("Enter a valid email address."))?;

    let credentials = {
        let db = state.pool.get().await?;
        credentials_by_id()
            .bind(&db, &user.id)
            .opt()
            .await?
            .or_not_found()?
    };

    match password::verify(&params.password, Some(&credentials.password)).await? {
        Verified::Incorrect => {
            return Err(ApiError::bad_request(
                "invalid_password",
                "incorrect current password provided",
            ));
        }
        Verified::Correct | Verified::Outdated => {}
    }

    let email_str: &str = email.as_ref();
    if email_str.eq_ignore_ascii_case(&credentials.email) {
        return Err(ApiError::bad_request(
            "same_email",
            "That is already your email address.",
        ));
    }

    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    let updated = match update_email()
        .params(
            &tx,
            &UpdateEmailParams {
                new_email: email_str,
                id: user.id,
            },
        )
        .opt()
        .await
    {
        Ok(updated) => updated,
        Err(err) if err.code() == Some(&SqlState::UNIQUE_VIOLATION) => {
            return Err(email_in_use());
        }
        Err(err) => return Err(err.into()),
    };
    if updated.is_none() {
        return Err(email_in_use());
    }
    delete_reset_tokens().bind(&tx, &user.id).await?;
    delete_user_sessions().bind(&tx, &user.id).await?;
    let jar = client.log_in(&tx, &state.config, user.id).await?;
    tx.commit().await?;

    let current_user = CurrentUser::load(&db, &state.config.storage_url, user.id).await?;
    Ok((jar, Json(current_user)))
}

fn email_in_use() -> ApiError {
    ApiError::bad_request("email_in_use", "An account with that email already exists.")
}
