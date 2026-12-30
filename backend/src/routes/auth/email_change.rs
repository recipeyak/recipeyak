use axum::extract::State;
use axum_extra::extract::CookieJar;
use cornucopia::client::Params as _;
use cornucopia::queries::auth::{
    InsertEmailChangeTokenParams, UpdateEmailParams, consume_email_change_token,
    credentials_by_email, credentials_by_id, delete_email_change_tokens, delete_reset_tokens,
    insert_email_change_token, update_email,
};
use cornucopia::queries::session::delete_user_sessions;
use cornucopia::queries::user::{SessionUserParams, session_user};
use lettre::Address;
use serde::{Deserialize, Serialize};
use tokio_postgres::error::SqlState;
use utoipa::ToSchema;

use crate::AppState;
use crate::auth::password::{self, Verified};
use crate::auth::session::{Client, hash_session_key};
use crate::error::{ApiError, OrNotFound};
use crate::extract::Json;
use crate::extract::user::User;
use crate::random::random_string;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserEmailChangeParams {
    email: String,
    password: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserEmailChangeResponse {
    detail: &'static str,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserEmailChangeConfirmParams {
    token: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserEmailChangeConfirmResponse {
    detail: &'static str,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/email/change/",
    operation_id = "UserEmailChange",
    request_body = UserEmailChangeParams,
    responses((status = 200, description = "Successful response.", body = UserEmailChangeResponse)),
)]
pub async fn request_view(
    State(state): State<AppState>,
    user: User,
    Json(params): Json<UserEmailChangeParams>,
) -> Result<Json<UserEmailChangeResponse>, ApiError> {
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

    let token = random_string(32);
    {
        let db = state.pool.get().await?;
        if credentials_by_email()
            .bind(&db, &email_str)
            .opt()
            .await?
            .is_some()
        {
            return Err(email_in_use());
        }
        insert_email_change_token()
            .params(
                &db,
                &InsertEmailChangeTokenParams {
                    user_id: user.id,
                    token: &token,
                    current_email: &credentials.email,
                    new_email: email_str,
                },
            )
            .await?;
    }

    let body = format!(
        "\
You're receiving this email because you requested an email change for your user account at https://recipeyak.com.

Please go to the following page to confirm your new email address:
    https://recipeyak.com/email-change/confirm/{token}
"
    );
    state
        .mailer
        .send(email, "Confirm email change for RecipeYak", body)
        .await?;

    Ok(Json(UserEmailChangeResponse {
        detail: "Verification email sent.",
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/email/change/confirm/",
    operation_id = "UserEmailChangeConfirm",
    request_body = UserEmailChangeConfirmParams,
    responses((status = 200, description = "Successful response.", body = UserEmailChangeConfirmResponse)),
)]
pub async fn confirm_view(
    State(state): State<AppState>,
    client: Client,
    Json(params): Json<UserEmailChangeConfirmParams>,
) -> Result<(CookieJar, Json<UserEmailChangeConfirmResponse>), ApiError> {
    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    let consumed = consume_email_change_token()
        .bind(&tx, &params.token)
        .opt()
        .await?
        .ok_or_else(|| {
            ApiError::bad_request("invalid_or_expired_token", "Invalid or expired token.")
        })?;

    let updated = match update_email()
        .params(
            &tx,
            &UpdateEmailParams {
                new_email: &consumed.new_email,
                id: consumed.user_id,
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

    delete_email_change_tokens()
        .bind(&tx, &consumed.user_id)
        .await?;
    delete_reset_tokens().bind(&tx, &consumed.user_id).await?;

    let is_same_user = match client.session_key() {
        Some(session_key) => {
            let session_key_hash = hash_session_key(session_key);
            session_user()
                .params(
                    &tx,
                    &SessionUserParams {
                        session_key_hash: &session_key_hash,
                        session_key,
                    },
                )
                .opt()
                .await?
                .is_some_and(|row| row.id == consumed.user_id)
        }
        None => false,
    };
    delete_user_sessions().bind(&tx, &consumed.user_id).await?;
    let jar = if is_same_user {
        client.log_in(&tx, &state.config, consumed.user_id).await?
    } else {
        client.into_jar()
    };
    tx.commit().await?;

    Ok((
        jar,
        Json(UserEmailChangeConfirmResponse {
            detail: "Email address updated.",
        }),
    ))
}

fn email_in_use() -> ApiError {
    ApiError::bad_request("email_in_use", "An account with that email already exists.")
}
