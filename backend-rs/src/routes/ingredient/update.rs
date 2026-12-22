//! Port of `recipeyak.api.ingredient_update_view`.
//!
//! PATCH /api/v1/ingredients/{ingredient_id}/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::ingredient::{
    TeamIngredientParams, UpdateIngredientParams, team_ingredient, update_ingredient,
};
use serde::Deserialize;
use serde_with::serde_as;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path, Trim};
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, record_change};
use crate::serializers::recipe::Ingredient;
use crate::versioning::save_recipe_version;

/// Fields left out, or `null`, are unchanged.
#[serde_as]
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IngredientUpdateParams {
    /// The new quantity of the Ingredient.
    #[serde(default)]
    #[serde_as(as = "Option<Trim>")]
    #[schema(required = false)]
    quantity: Option<String>,
    /// The new name of the Ingredient.
    #[serde(default)]
    #[serde_as(as = "Option<Trim>")]
    #[schema(required = false)]
    name: Option<String>,
    /// The new description of the Ingredient.
    #[serde(default)]
    #[serde_as(as = "Option<Trim>")]
    #[schema(required = false)]
    description: Option<String>,
    /// The new position of the Ingredient.
    #[serde(default)]
    #[schema(required = false)]
    position: Option<String>,
    /// Whether the Ingredient is required for the Recipe.
    #[serde(default)]
    #[schema(required = false)]
    optional: Option<bool>,
}

#[utoipa::path(
    patch,
    path = "/api/v1/ingredients/{ingredient_id}/",
    operation_id = "IngredientUpdate",
    params(("ingredient_id" = i32, Path, description = "Unique ID of the ingredient.")),
    request_body = IngredientUpdateParams,
    responses((status = 200, description = "Successful response.", body = Ingredient)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(ingredient_id): Path<i32>,
    Json(params): Json<IngredientUpdateParams>,
) -> Result<Json<Ingredient>, ApiError> {
    let tx = db.transaction().await?;
    let mut ingredient = team_ingredient()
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
    let before = super::to_text(&ingredient);
    if let Some(quantity) = params.quantity {
        ingredient.quantity = quantity;
    }
    if let Some(name) = params.name {
        ingredient.name = name;
    }
    if let Some(description) = params.description {
        ingredient.description = description;
    }
    if let Some(position) = params.position {
        ingredient.position = position;
    }
    if let Some(optional) = params.optional {
        ingredient.optional = optional;
    }
    update_ingredient()
        .params(
            &tx,
            &UpdateIngredientParams {
                quantity: &ingredient.quantity,
                name: &ingredient.name,
                description: &ingredient.description,
                position: &ingredient.position,
                optional: ingredient.optional,
                id: ingredient.id,
            },
        )
        .await?;
    record_change(
        &tx,
        ingredient.recipe_id,
        user.id,
        ChangeType::IngredientUpdate,
        before,
        super::to_text(&ingredient),
    )
    .await?;
    save_recipe_version(&tx, ingredient.recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, ingredient.recipe_id, team.id).await;
    Ok(Json(ingredient.into()))
}
