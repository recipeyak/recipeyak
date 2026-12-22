//! Port of `recipeyak.api.team_update_view`.
//!
//! PATCH /api/v1/t/{team_id}/

use cornucopia::client::Params as _;
use cornucopia::queries::team::{ActiveTeamParams, UpdateTeamParams, active_team, update_team};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::is_admin;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TeamUpdateParams {
    name: String,
}

#[derive(Serialize, ToSchema)]
pub struct TeamUpdateResponse {
    id: i32,
    name: String,
}

#[utoipa::path(
    patch,
    path = "/api/v1/t/{team_id}/",
    operation_id = "TeamUpdate",
    params(("team_id" = i32, Path)),
    request_body = TeamUpdateParams,
    responses((status = 200, description = "Successful response.", body = TeamUpdateResponse)),
)]
pub async fn update_view(
    user: User,
    db: Db,
    Path(team_id): Path<i32>,
    Json(TeamUpdateParams { name }): Json<TeamUpdateParams>,
) -> Result<Json<TeamUpdateResponse>, ApiError> {
    active_team()
        .params(
            &db,
            &ActiveTeamParams {
                team_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    if !is_admin(&db, team_id, user.id).await? {
        return Err(ApiError::forbidden(
            "insufficent_permissions",
            "Must be a team admin for updates.",
        ));
    }
    // Django also makes the user an active admin, which they have to be to
    // get here.
    update_team()
        .params(
            &db,
            &UpdateTeamParams {
                name: &name,
                id: team_id,
            },
        )
        .await?;

    Ok(Json(TeamUpdateResponse { id: team_id, name }))
}
