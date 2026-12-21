//! Ports of `recipeyak.api.cook_checklist_retrieve_view`, which of the
//! recipe's ingredients are checked off by ingredient id, and
//! `cook_checklist_create_view`.
//!
//! GET /api/v1/cook-checklist/{recipe_id}/
//! POST /api/v1/cook-checklist/{recipe_id}/

use std::collections::BTreeMap;

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::cook_checklist::{
    CookChecklistParams, UpsertCookChecklistCheckParams, cook_checklist,
    upsert_cook_checklist_check,
};
use cornucopia::queries::recipe::{RecipeExistsParams, recipe_exists};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::Team;
use crate::extract::{Json, Path};
use crate::realtime::publish_cook_checklist;

#[utoipa::path(
    get,
    path = "/api/v1/cook-checklist/{recipe_id}/",
    operation_id = "CookChecklistRetrieve",
    params(("recipe_id" = i32, Path)),
    responses((status = 200, description = "Successful response.", body = BTreeMap<String, bool>)),
)]
pub async fn retrieve_view(
    team: Team,
    db: Db,
    Path(recipe_id): Path<i32>,
) -> Result<Json<BTreeMap<i32, bool>>, ApiError> {
    let checks = cook_checklist()
        .params(
            &db,
            &CookChecklistParams {
                recipe_id,
                team_id: team.id,
            },
        )
        .all()
        .await?
        .into_iter()
        .map(|row| (row.ingredient_id, row.checked))
        .collect();
    Ok(Json(checks))
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct CookChecklistCreateParams {
    ingredient_id: i32,
    checked: bool,
}

#[derive(Serialize, ToSchema)]
pub struct CookChecklistCreateResponse {
    ingredient_id: i32,
    checked: bool,
}

/// Port of `recipeyak.api.cook_checklist_create_view`: checks or unchecks
/// one of the recipe's ingredients.
#[utoipa::path(
    post,
    path = "/api/v1/cook-checklist/{recipe_id}/",
    operation_id = "CookChecklistCreate",
    params(("recipe_id" = i32, Path)),
    request_body = CookChecklistCreateParams,
    responses((status = 200, description = "Successful response.", body = CookChecklistCreateResponse)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    team: Team,
    db: Db,
    Path(recipe_id): Path<i32>,
    Json(CookChecklistCreateParams {
        ingredient_id,
        checked,
    }): Json<CookChecklistCreateParams>,
) -> Result<Json<CookChecklistCreateResponse>, ApiError> {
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
    // Like Django, the ingredient isn't checked to be the recipe's, and a
    // missing one is a 500 from the foreign key.
    upsert_cook_checklist_check()
        .params(
            &db,
            &UpsertCookChecklistCheckParams {
                recipe_id,
                ingredient_id,
                checked,
            },
        )
        .await?;

    publish_cook_checklist(&state, recipe_id, team.id, ingredient_id, checked).await;
    Ok(Json(CookChecklistCreateResponse {
        ingredient_id,
        checked,
    }))
}
