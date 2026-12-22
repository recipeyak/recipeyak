//! Port of `recipeyak.api.team_update_view`.
//!
//! PATCH /api/v1/t/{team_id}/

use cornucopia::client::Params as _;
use cornucopia::queries::team::{UpdateTeamParams, update_team};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::team::TeamAdmin;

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
    TeamAdmin { team_id }: TeamAdmin,
    db: Db,
    Json(TeamUpdateParams { name }): Json<TeamUpdateParams>,
) -> Result<Json<TeamUpdateResponse>, ApiError> {
    // Django also makes the user an active admin, which `TeamAdmin`
    // already requires.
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
