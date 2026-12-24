mod ably;
mod algolia;
mod login;
pub mod passkey;
mod password_change;
mod password_reset;
mod registration;

use axum_extra::extract::CookieJar;
use cornucopia::client::Params as _;
use cornucopia::queries::auth::{
    UpdatePasswordParams, UserCredentials, delete_reset_tokens, update_password,
};
use cornucopia::queries::passkey::delete_user_passkeys;
use cornucopia::queries::session::delete_user_sessions;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::auth::password;
use crate::auth::session::Client;
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(ably::retrieve_view))
        .routes(routes!(algolia::retrieve_view))
        .routes(routes!(login::login_view))
        .routes(routes!(login::logout_view))
        .routes(routes!(passkey::login_start_view))
        .routes(routes!(passkey::login_view))
        .routes(routes!(passkey::signup_start_view))
        .routes(routes!(passkey::signup_view))
        .routes(routes!(registration::create_view))
        .routes(routes!(password_change::update_view))
        .routes(routes!(password_change::set_view))
        .routes(routes!(password_reset::reset_view))
        .routes(routes!(password_reset::confirm_view))
}

/// Changes the password and replaces all of the user's sessions with a new
/// one for this client. Returns `None` if the password was changed since
/// `user` was read.
///
/// The other sessions have to be deleted, as requests are authenticated by the
/// session's user id alone.
async fn set_password(
    state: &AppState,
    client: Client,
    user: &UserCredentials,
    new_password: &str,
    remove_passkeys: bool,
) -> Result<Option<CookieJar>, ApiError> {
    let new = password::hash(new_password).await?;

    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    let updated = update_password()
        .params(
            &tx,
            &UpdatePasswordParams {
                new: &new,
                id: user.id,
                current: &user.password,
            },
        )
        .opt()
        .await?;
    if updated.is_none() {
        return Ok(None);
    }
    delete_reset_tokens().bind(&tx, &user.id).await?;
    if remove_passkeys {
        delete_user_passkeys().bind(&tx, &user.id).await?;
    }
    delete_user_sessions().bind(&tx, &user.id).await?;
    let jar = client.log_in(&tx, &state.config, user.id).await?;
    tx.commit().await?;
    Ok(Some(jar))
}
