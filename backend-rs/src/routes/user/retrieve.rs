//! Port of `recipeyak.api.user_retrieve_view`.
//!
//! GET /api/v1/user/

use axum::extract::State;
use cornucopia::queries::user::user_profile;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::{Db, from_db};
use crate::error::{ApiError, OrNotFound};
use crate::extract::Json;
use crate::extract::user::User;
use crate::urls::avatar_url;

#[derive(Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    Light,
    Dark,
    DarkDimmed,
    Autumn,
    Solarized,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::DarkDimmed => "dark_dimmed",
            Theme::Autumn => "autumn",
            Theme::Solarized => "solarized",
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    Single,
    SyncWithSystem,
}

impl ThemeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            ThemeMode::Single => "single",
            ThemeMode::SyncWithSystem => "sync_with_system",
        }
    }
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
    has_password: bool,
}

impl CurrentUser {
    pub async fn load(db: &Db, storage_url: &Url, user_id: i32) -> Result<Self, ApiError> {
        let row = user_profile()
            .bind(db, &user_id)
            .opt()
            .await?
            .or_not_found()?;
        Ok(Self {
            id: row.id,
            avatar_url: avatar_url(storage_url, &row.email, row.profile_key.as_deref()),
            // `user.name or user.email`
            name: row
                .name
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| row.email.clone()),
            email: row.email,
            theme_day: from_db(&row.theme_day)?,
            theme_night: from_db(&row.theme_night)?,
            theme_mode: from_db(&row.theme_mode)?,
            schedule_team: row.schedule_team_id,
            calendar_id: row.pinned_calendar_id,
            has_password: row.has_password,
        })
    }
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
    Ok(Json(
        CurrentUser::load(&db, &state.config.storage_url, user.id).await?,
    ))
}
