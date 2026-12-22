//! Port of `recipeyak.api.ingredient_create_view`.
//!
//! POST /api/v1/recipes/{recipe_id}/ingredients/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::ingredient::{InsertIngredientParams, insert_ingredient};
use cornucopia::queries::recipe::{RecipeExistsParams, recipe_exists};
use serde::Deserialize;
use serde_with::serde_as;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path, Trim};
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, record_change};
use crate::serializers::recipe::Ingredient;
use crate::versioning::save_recipe_version;

#[serde_as]
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct IngredientCreateParams {
    #[serde_as(as = "Trim")]
    quantity: String,
    #[serde_as(as = "Trim")]
    name: String,
    #[serde_as(as = "Trim")]
    description: String,
    position: String,
    #[serde(default)]
    #[schema(required = false)]
    optional: Option<bool>,
}

#[utoipa::path(
    post,
    path = "/api/v1/recipes/{recipe_id}/ingredients/",
    operation_id = "IngredientCreate",
    params(("recipe_id" = i32, Path)),
    request_body = IngredientCreateParams,
    responses((status = 200, description = "Successful response.", body = Ingredient)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(recipe_id): Path<i32>,
    Json(params): Json<IngredientCreateParams>,
) -> Result<Json<Ingredient>, ApiError> {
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

    let tx = db.transaction().await?;
    let ingredient = insert_ingredient()
        .params(
            &tx,
            &InsertIngredientParams {
                recipe_id,
                quantity: params.quantity,
                name: params.name,
                description: params.description,
                position: params.position,
                optional: params.optional.unwrap_or(false),
            },
        )
        .one()
        .await?;
    record_change(
        &tx,
        recipe_id,
        user.id,
        ChangeType::IngredientCreate,
        "",
        super::to_text(&ingredient),
    )
    .await?;
    save_recipe_version(&tx, recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, recipe_id, team.id).await;
    Ok(Json(ingredient.into()))
}
