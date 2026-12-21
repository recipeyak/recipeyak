//! Port of `recipeyak.api.user_retrieve_view`.
//!
//! GET /api/v1/user/

use axum::extract::State;
use cornucopia::queries::user::user_profile;
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Json;
use crate::extract::user::User;
use crate::urls::avatar_url;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum Theme {
    Light,
    Dark,
    DarkDimmed,
    Autumn,
    Solarized,
}

impl Theme {
    fn parse(theme: &str) -> Result<Self, ApiError> {
        Ok(match theme {
            "light" => Theme::Light,
            "dark" => Theme::Dark,
            "dark_dimmed" => Theme::DarkDimmed,
            "autumn" => Theme::Autumn,
            "solarized" => Theme::Solarized,
            other => return Err(ApiError::internal(format!("unknown theme {other:?}"))),
        })
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum ThemeMode {
    Single,
    SyncWithSystem,
}

/// `serialize_user`
#[derive(Serialize, ToSchema)]
pub struct CurrentUser {
    id: i32,
    name: String,
    avatar_url: String,
    email: String,
    theme_day: Theme,
    theme_night: Theme,
    theme_mode: ThemeMode,
    #[schema(required)]
    schedule_team: Option<i32>,
    calendar_id: Option<i32>,
}

#[utoipa::path(
    get,
    path = "/api/v1/user/",
    operation_id = "UserRetrieve",
    responses((status = 200, description = "Successful response.", body = CurrentUser)),
)]
pub async fn retrieve_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
) -> Result<Json<CurrentUser>, ApiError> {
    let row = user_profile()
        .bind(&db, &user.id)
        .opt()
        .await?
        .or_not_found()?;
    let theme_mode = match row.theme_mode.as_str() {
        "single" => ThemeMode::Single,
        "sync_with_system" => ThemeMode::SyncWithSystem,
        other => return Err(ApiError::internal(format!("unknown theme mode {other:?}"))),
    };
    Ok(Json(CurrentUser {
        id: row.id,
        avatar_url: avatar_url(
            &state.config.storage_url,
            &row.email,
            row.profile_key.as_deref(),
        ),
        // `user.name or user.email`
        name: row
            .name
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| row.email.clone()),
        email: row.email,
        theme_day: Theme::parse(&row.theme_day)?,
        theme_night: Theme::parse(&row.theme_night)?,
        theme_mode,
        schedule_team: row.schedule_team_id,
        calendar_id: row.pinned_calendar_id,
    }))
}
