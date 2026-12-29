//! Authenticate requests using the session cookie.
//!
//! Changing the password doesn't invalidate the user's sessions by itself, so
//! the password views delete them.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum_extra::extract::CookieJar;
use cornucopia::client::Params as _;
use cornucopia::queries::session::{UpgradeSessionKeyParams, touch_session, upgrade_session_key};
use cornucopia::queries::user::{SessionUserParams, session_user};

use crate::AppState;
use crate::auth::session::{COOKIE_NAME, hash_session_key};
use crate::db::DbPool;
use crate::error::ApiError;

#[derive(Debug, Clone)]
pub struct User {
    pub id: i32,
    pub schedule_team_id: Option<i32>,
    pub pinned_calendar_id: Option<i32>,
    pub session_key_hash: String,
}

/// Extracting a `User` rejects anonymous requests with `not_authenticated`.
/// The result is cached on the request so other extractors can reuse it.
impl FromRequestParts<AppState> for User {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(user) = parts.extensions.get::<User>() {
            return Ok(user.clone());
        }
        let jar = CookieJar::from_headers(&parts.headers);
        let session_key = jar.get(COOKIE_NAME).map(|c| c.value());
        let user = authenticate(&state.pool, session_key)
            .await?
            .ok_or_else(ApiError::not_authenticated)?;
        parts.extensions.insert(user.clone());
        Ok(user)
    }
}

/// Instrumented here rather than on the extractor so cache hits don't add spans.
#[tracing::instrument(name = "User", skip_all, fields(sentry.op = "extract"))]
async fn authenticate(pool: &DbPool, session_key: Option<&str>) -> Result<Option<User>, ApiError> {
    let Some(session_key) = session_key else {
        return Ok(None);
    };
    let session_key_hash = hash_session_key(session_key);
    let client = pool.get().await?;
    let Some(row) = session_user()
        .params(
            &client,
            &SessionUserParams {
                session_key_hash: &session_key_hash,
                session_key,
            },
        )
        .opt()
        .await?
    else {
        return Ok(None);
    };
    if row.is_legacy {
        upgrade_session_key()
            .params(
                &client,
                &UpgradeSessionKeyParams {
                    session_key_hash: &session_key_hash,
                    session_key,
                },
            )
            .await?;
    }
    if row.is_stale {
        touch_session().bind(&client, &session_key_hash).await?;
    }
    Ok(Some(User {
        id: row.id,
        schedule_team_id: row.schedule_team_id,
        pinned_calendar_id: row.pinned_calendar_id,
        session_key_hash,
    }))
}
