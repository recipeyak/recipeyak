//! Port of `recipeyak.api.ingredient_delete_view`.
//!
//! DELETE /api/v1/ingredients/{ingredient_id}/

use axum::extract::State;
use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::ingredient::{TeamIngredientParams, delete_ingredient, team_ingredient};

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Path;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, record_change};
use crate::versioning::save_recipe_version;

#[utoipa::path(
    delete,
    path = "/api/v1/ingredients/{ingredient_id}/",
    operation_id = "IngredientDelete",
    params(("ingredient_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(ingredient_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    let tx = db.transaction().await?;
    let ingredient = team_ingredient()
        .params(
            &tx,
            &TeamIngredientParams {
                id: ingredient_id,
                team_id: team.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    record_change(
        &tx,
        ingredient.recipe_id,
        user.id,
        ChangeType::IngredientDelete,
        super::to_text(&ingredient),
        "",
    )
    .await?;
    delete_ingredient().bind(&tx, &ingredient.id).await?;
    save_recipe_version(&tx, ingredient.recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, ingredient.recipe_id, team.id).await;
    Ok(StatusCode::NO_CONTENT)
}
