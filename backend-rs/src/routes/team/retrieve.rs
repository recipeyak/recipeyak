//! Port of `recipeyak.api.team_retrieve_view`.
//!
//! GET /api/v1/t/{team_id}/

use cornucopia::client::Params as _;
use cornucopia::queries::team::{ActiveTeamParams, active_team};
use serde::Serialize;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};

#[derive(Serialize, ToSchema)]
pub struct TeamRetrieveResponse {
    id: i32,
    name: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/t/{team_id}/",
    operation_id = "TeamRetrieve",
    params(("team_id" = i32, Path)),
    responses((status = 200, description = "Successful response.", body = TeamRetrieveResponse)),
)]
pub async fn retrieve_view(
    user: User,
    db: Db,
    Path(team_id): Path<i32>,
) -> Result<Json<TeamRetrieveResponse>, ApiError> {
    let team = active_team()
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
    Ok(Json(TeamRetrieveResponse {
        id: team.id,
        name: team.name,
    }))
}
