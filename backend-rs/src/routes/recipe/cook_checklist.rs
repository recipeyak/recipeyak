//! Port of `recipeyak.api.cook_checklist_retrieve_view`: which of the
//! recipe's ingredients are checked off, by ingredient id.
//!
//! GET /api/v1/cook-checklist/{recipe_id}/

use std::collections::BTreeMap;

use cornucopia::client::Params as _;
use cornucopia::queries::cook_checklist::{CookChecklistParams, cook_checklist};

use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::Team;
use crate::extract::{Json, Path};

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
