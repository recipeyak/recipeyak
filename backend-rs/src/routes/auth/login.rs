//! Ports of `recipeyak.api.user_login_view` and `user_logout_view`.
//!
//! POST /api/v1/auth/login/
//! POST /api/v1/auth/logout/

use axum::extract::State;
use axum_extra::extract::CookieJar;
use cornucopia::client::Params as _;
use cornucopia::queries::auth::{
    UpdatePasswordParams, credentials_by_email, update_last_login, update_password,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AppState;
use crate::auth::password::{self, Verified};
use crate::auth::session::Client;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;
use crate::routes::user::CurrentUser;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserLoginParams {
    email: String,
    password: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserLoginResponse {
    user: CurrentUser,
}

#[derive(Serialize, ToSchema)]
pub struct UserLogoutResponse {
    detail: &'static str,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/login/",
    operation_id = "UserLogin",
    request_body = UserLoginParams,
    responses((status = 200, description = "Successful response.", body = UserLoginResponse)),
)]
pub async fn login_view(
    State(state): State<AppState>,
    client: Client,
    Json(params): Json<UserLoginParams>,
) -> Result<(CookieJar, Json<UserLoginResponse>), ApiError> {
    // Checked out only around queries, as hashing is slow.
    let user = {
        let db = state.pool.get().await?;
        credentials_by_email()
            .bind(&db, &params.email)
            .opt()
            .await?
    };
    let encoded = user.as_ref().map(|user| user.password.as_str());
    let verified = password::verify(&params.password, encoded).await?;
    let Some(user) = user.filter(|_| verified != Verified::Incorrect) else {
        return Err(invalid_credentials());
    };
    let new_password = match verified {
        Verified::Outdated => Some(password::hash(&params.password).await?),
        _ => None,
    };

    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    if let Some(new) = &new_password {
        update_password()
            .params(
                &tx,
                &UpdatePasswordParams {
                    new,
                    id: user.id,
                    current: &user.password,
                },
            )
            .opt()
            .await?
            .ok_or_else(invalid_credentials)?;
    }
    update_last_login().bind(&tx, &user.id).await?;
    let password = new_password.as_ref().unwrap_or(&user.password);
    let jar = client.log_in(&tx, &state.config, user.id, password).await?;
    tx.commit().await?;

    let user = CurrentUser::load(&db, &state.config.storage_url, user.id).await?;
    Ok((jar, Json(UserLoginResponse { user })))
}

fn invalid_credentials() -> ApiError {
    ApiError::bad_request("invalid_credentials", "invalid email or password")
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/logout/",
    operation_id = "UserLogout",
    responses((status = 200, description = "Successful response.", body = UserLogoutResponse)),
)]
pub async fn logout_view(
    _user: User,
    db: Db,
    client: Client,
) -> Result<(CookieJar, Json<UserLogoutResponse>), ApiError> {
    let jar = client.log_out(&db).await?;
    Ok((
        jar,
        Json(UserLogoutResponse {
            detail: "Successfully logged out.",
        }),
    ))
}
