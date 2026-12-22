//! Port of `recipeyak.api.user_delete_view`.
//!
//! DELETE /api/v1/user/

use axum::http::StatusCode;
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::Cookie;
use cornucopia::queries::user::delete_user;

use crate::db::Db;
use crate::error::ApiError;
use crate::extract::user::{SESSION_COOKIE_NAME, User};

#[utoipa::path(
    delete,
    path = "/api/v1/user/",
    operation_id = "UserDelete",
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    user: User,
    db: Db,
    jar: CookieJar,
) -> Result<(CookieJar, StatusCode), ApiError> {
    // One statement, so it's atomic without a transaction. It deletes the
    // user's sessions too, which is Django's `logout()`, along with the cookie.
    delete_user().bind(&db, &user.id).await?;
    let jar = jar.remove(Cookie::build(SESSION_COOKIE_NAME).path("/"));
    Ok((jar, StatusCode::NO_CONTENT))
}
