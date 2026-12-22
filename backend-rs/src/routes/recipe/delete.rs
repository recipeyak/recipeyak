//! Port of `recipeyak.api.recipe_delete_view`.
//!
//! DELETE /api/v1/recipes/{recipe_id}/

use axum::extract::State;
use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{DeleteRecipesParams, delete_recipes};

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Path;
use crate::extract::team::Team;
use crate::realtime::publish_recipe;

#[utoipa::path(
    delete,
    path = "/api/v1/recipes/{recipe_id}/",
    operation_id = "RecipeDelete",
    params(("recipe_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    State(state): State<AppState>,
    team: Team,
    db: Db,
    Path(recipe_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    // One statement, so it's atomic without a transaction. No version is
    // saved: the last one already has the recipe as it was.
    delete_recipes()
        .params(
            &db,
            &DeleteRecipesParams {
                ids: [recipe_id].as_slice(),
                team_id: team.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;

    publish_recipe(&state, recipe_id, team.id).await;
    Ok(StatusCode::NO_CONTENT)
}
