//! Port of `recipeyak.api.step_update_view`.
//!
//! PATCH /api/v1/steps/{step_id}/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::step::{TeamStepParams, UpdateStepParams, team_step, update_step};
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
use crate::serializers::recipe::Step;
use crate::versioning::save_recipe_version;

/// Fields left out, or `null`, are unchanged.
#[serde_as]
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct StepUpdateParams {
    #[serde(default)]
    #[serde_as(as = "Option<Trim>")]
    #[schema(required = false)]
    text: Option<String>,
    #[serde(default)]
    #[schema(required = false)]
    position: Option<String>,
}

#[utoipa::path(
    patch,
    path = "/api/v1/steps/{step_id}/",
    operation_id = "StepUpdate",
    params(("step_id" = i32, Path)),
    request_body = StepUpdateParams,
    responses((status = 200, description = "Successful response.", body = Step)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(step_id): Path<i32>,
    Json(params): Json<StepUpdateParams>,
) -> Result<Json<Step>, ApiError> {
    let tx = db.transaction().await?;
    let mut step = team_step()
        .params(
            &tx,
            &TeamStepParams {
                id: step_id,
                team_id: team.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    let before = step.text.clone();
    if let Some(text) = params.text {
        step.text = text;
    }
    if let Some(position) = params.position {
        step.position = position;
    }
    update_step()
        .params(
            &tx,
            &UpdateStepParams {
                text: &step.text,
                position: &step.position,
                id: step.id,
            },
        )
        .await?;
    record_change(
        &tx,
        step.recipe_id,
        user.id,
        ChangeType::StepUpdate,
        before,
        step.text.as_str(),
    )
    .await?;
    save_recipe_version(&tx, step.recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, step.recipe_id, team.id).await;
    Ok(Json(step.into()))
}
