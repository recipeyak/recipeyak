//! Port of `recipeyak.api.user_update_view`.
//!
//! PATCH /api/v1/user/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::team::{IsActiveMemberParams, is_active_member};
use cornucopia::queries::user::{UpdateUserParams, update_user};
use serde::Deserialize;
use utoipa::ToSchema;

use super::retrieve::{CurrentUser, Theme, ThemeMode};
use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserUpdateParams {
    name: Option<String>,
    schedule_team: Option<i32>,
    theme_day: Option<Theme>,
    theme_night: Option<Theme>,
    theme_mode: Option<ThemeMode>,
}

#[utoipa::path(
    patch,
    path = "/api/v1/user/",
    operation_id = "UserUpdate",
    request_body = UserUpdateParams,
    responses((status = 200, description = "Successful response.", body = CurrentUser)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
    Json(params): Json<UserUpdateParams>,
) -> Result<Json<CurrentUser>, ApiError> {
    if let Some(team_id) = params.schedule_team {
        let is_member = is_active_member()
            .params(
                &db,
                &IsActiveMemberParams {
                    team_id,
                    user_id: user.id,
                },
            )
            .one()
            .await?;
        if !is_member {
            return Err(ApiError::NotFound);
        }
    }
    update_user()
        .params(
            &db,
            &UpdateUserParams {
                name: params.name,
                schedule_team_id: params.schedule_team,
                theme_day: params.theme_day.map(Theme::as_str),
                theme_night: params.theme_night.map(Theme::as_str),
                theme_mode: params.theme_mode.map(ThemeMode::as_str),
                id: user.id,
            },
        )
        .await?;
    Ok(Json(
        CurrentUser::load(&db, &state.config.storage_url, user.id).await?,
    ))
}
