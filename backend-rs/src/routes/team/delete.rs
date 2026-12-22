//! Port of `recipeyak.api.team_delete_view`.
//!
//! DELETE /api/v1/t/{team_id}/

use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{DeleteRecipesParams, delete_recipes};
use cornucopia::queries::team::{active_team_ids, delete_team, team_recipe_ids};

use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::TeamAdmin;
use crate::extract::user::User;

#[utoipa::path(
    delete,
    path = "/api/v1/t/{team_id}/",
    operation_id = "TeamDelete",
    params(("team_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    user: User,
    TeamAdmin { team_id }: TeamAdmin,
    mut db: Db,
) -> Result<StatusCode, ApiError> {
    let tx = db.transaction().await?;
    let team_ids = active_team_ids().bind(&tx, &user.id).all().await?;
    // don't allow deleting last team
    if team_ids.len() <= 1 {
        return Err(ApiError::forbidden(
            "forbidden",
            "You cannot delete this team.",
        ));
    }

    let recipe_ids = team_recipe_ids().bind(&tx, &team_id).all().await?;
    delete_recipes()
        .params(
            &tx,
            &DeleteRecipesParams {
                ids: &recipe_ids,
                team_id,
            },
        )
        .all()
        .await?;
    delete_team().bind(&tx, &team_id).await?;
    tx.commit().await?;

    Ok(StatusCode::NO_CONTENT)
}
