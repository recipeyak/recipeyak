//! Ports of `recipeyak.api.session_list_view`, `session_delete_all_view`, and
//! `session_delete_view`.
//!
//! GET /api/v1/sessions/
//! DELETE /api/v1/sessions/
//! DELETE /api/v1/sessions/{session_id}/

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::session::{
    DeleteOtherSessionsParams, DeleteSessionParams, UserSessionsParams, delete_other_sessions,
    delete_session, user_sessions,
};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::user_agent;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_view, delete_all_view))
        .routes(routes!(delete_view))
}

#[derive(Serialize, ToSchema)]
pub struct SessionListItem {
    id: String,
    device: SessionDevice,
    last_activity: DateTime<Utc>,
    #[schema(required)]
    ip: Option<String>,
    current: bool,
}

#[derive(Serialize, ToSchema)]
pub struct SessionDevice {
    #[schema(required)]
    kind: Option<DeviceKind>,
    #[schema(required)]
    os: Option<&'static str>,
    #[schema(required)]
    browser: Option<&'static str>,
}

impl SessionDevice {
    pub fn from_user_agent(user_agent: Option<&str>) -> Self {
        let device = user_agent::parse(user_agent.unwrap_or_default());
        Self {
            kind: device.kind.map(|kind| match kind {
                "mobile" => DeviceKind::Mobile,
                _ => DeviceKind::Desktop,
            }),
            os: device.os,
            browser: device.browser,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum DeviceKind {
    Mobile,
    Desktop,
}

#[utoipa::path(
    get,
    path = "/api/v1/sessions/",
    operation_id = "SessionList",
    responses((status = 200, description = "Successful response.", body = Vec<SessionListItem>)),
)]
pub async fn list_view(user: User, db: Db) -> Result<Json<Vec<SessionListItem>>, ApiError> {
    let sessions = user_sessions()
        .params(
            &db,
            &UserSessionsParams {
                current_key: &user.session_key,
                user_id: user.id,
            },
        )
        .all()
        .await?
        .into_iter()
        .map(|session| SessionListItem {
            current: session.current,
            id: session.id,
            // Django asserts every session has a user agent and 500s; this
            // shows the device as unknown instead.
            device: SessionDevice::from_user_agent(session.user_agent.as_deref()),
            last_activity: session.last_activity,
            ip: session.ip,
        })
        .collect();
    Ok(Json(sessions))
}

/// Logs the user out everywhere else, keeping the current session.
#[utoipa::path(
    delete,
    path = "/api/v1/sessions/",
    operation_id = "SessionDeleteAll",
    responses((status = 204, description = "No content")),
)]
pub async fn delete_all_view(user: User, db: Db) -> Result<StatusCode, ApiError> {
    delete_other_sessions()
        .params(
            &db,
            &DeleteOtherSessionsParams {
                user_id: user.id,
                current_key: &user.session_key,
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/api/v1/sessions/{session_id}/",
    operation_id = "SessionDelete",
    params(("session_id" = String, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    user: User,
    db: Db,
    Path(session_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    delete_session()
        .params(
            &db,
            &DeleteSessionParams {
                id: &session_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    Ok(StatusCode::NO_CONTENT)
}
