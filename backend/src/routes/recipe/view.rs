//! Port of `recipeyak.api.recipe_view_create_view`.
//!
//! POST /api/v1/recipes/{recipe_id}/view

use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{
    RecipeExistsParams, RecordRecipeViewParams, recipe_exists, record_recipe_view,
};

use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Path;
use crate::extract::team::Team;
use crate::extract::user::User;

#[utoipa::path(
    post,
    path = "/api/v1/recipes/{recipe_id}/view",
    operation_id = "RecipeViewCreate",
    description = "Record that the user opened the recipe. Separate from the recipe GET so\nprefetching a recipe doesn't count as viewing it.",
    params(("recipe_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn view_create_view(
    user: User,
    team: Team,
    db: Db,
    Path(recipe_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    let exists = recipe_exists()
        .params(
            &db,
            &RecipeExistsParams {
                id: recipe_id,
                team_id: team.id,
            },
        )
        .one()
        .await?;
    if !exists {
        return Err(ApiError::NotFound);
    }
    record_recipe_view()
        .params(
            &db,
            &RecordRecipeViewParams {
                recipe_id,
                user_id: user.id,
            },
        )
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
