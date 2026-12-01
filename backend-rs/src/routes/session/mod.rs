//! Port of `recipeyak.api.session_list_view`.
//!
//! GET /api/v1/sessions/

use chrono::{DateTime, Utc};
use cornucopia::queries::session::user_sessions;
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;
use crate::user_agent;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(list_view))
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
struct SessionDevice {
    #[schema(required)]
    kind: Option<DeviceKind>,
    #[schema(required)]
    os: Option<&'static str>,
    #[schema(required)]
    browser: Option<&'static str>,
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
        .bind(&db, &user.id)
        .all()
        .await?
        .into_iter()
        .map(|session| {
            // Django asserts every session has a user agent and 500s; this
            // shows the device as unknown instead.
            let device = user_agent::parse(session.user_agent.as_deref().unwrap_or_default());
            SessionListItem {
                current: session.session_key == user.session_key,
                id: session.session_key,
                device: SessionDevice {
                    kind: device.kind.map(|kind| match kind {
                        "mobile" => DeviceKind::Mobile,
                        _ => DeviceKind::Desktop,
                    }),
                    os: device.os,
                    browser: device.browser,
                },
                last_activity: session.last_activity,
                ip: session.ip,
            }
        })
        .collect();
    Ok(Json(sessions))
}
