//! Port of `recipeyak.api.recipe_retrieve_view`.
//!
//! GET /api/v1/recipes/{recipe_id}/

use axum::extract::State;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::serializers::recipe::Recipe;

#[utoipa::path(
    get,
    path = "/api/v1/recipes/{recipe_id}/",
    operation_id = "RecipeRetrieve",
    params(("recipe_id" = i32, Path)),
    responses((status = 200, description = "Successful response.", body = Recipe)),
)]
pub async fn retrieve_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    db: Db,
    Path(recipe_id): Path<i32>,
) -> Result<Json<Recipe>, ApiError> {
    let recipe = Recipe::load(&db, &state.config.storage_url, &user, team.id, recipe_id).await?;
    Ok(Json(recipe))
}
