//! Port of `recipeyak.api.step_create_view`.
//!
//! POST /api/v1/recipes/{recipe_id}/steps/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{RecipeExistsParams, recipe_exists};
use cornucopia::queries::step::{InsertStepParams, insert_step};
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
use crate::serializers::recipe::Step;
use crate::versioning::save_recipe_version;

#[serde_as]
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct StepCreateParams {
    #[serde_as(as = "Trim")]
    text: String,
    position: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/recipes/{recipe_id}/steps/",
    operation_id = "StepCreate",
    params(("recipe_id" = i32, Path)),
    request_body = StepCreateParams,
    responses((status = 200, description = "Successful response.", body = Step)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(recipe_id): Path<i32>,
    Json(StepCreateParams { text, position }): Json<StepCreateParams>,
) -> Result<Json<Step>, ApiError> {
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
    let step = insert_step()
        .params(
            &tx,
            &InsertStepParams {
                recipe_id,
                text,
                position,
            },
        )
        .one()
        .await?;
    record_change(
        &tx,
        recipe_id,
        user.id,
        ChangeType::StepCreate,
        "",
        step.text.as_str(),
    )
    .await?;
    save_recipe_version(&tx, recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, recipe_id, team.id).await;
    Ok(Json(step.into()))
}
