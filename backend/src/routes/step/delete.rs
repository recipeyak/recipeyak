//! Port of `recipeyak.api.step_delete_view`.
//!
//! DELETE /api/v1/steps/{step_id}/

use axum::extract::State;
use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::step::{TeamStepParams, delete_step, team_step};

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
    path = "/api/v1/steps/{step_id}/",
    operation_id = "StepDelete",
    params(("step_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(step_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    let tx = db.transaction().await?;
    let step = team_step()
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
    record_change(
        &tx,
        step.recipe_id,
        user.id,
        ChangeType::StepDelete,
        step.text,
        "",
    )
    .await?;
    delete_step().bind(&tx, &step.id).await?;
    save_recipe_version(&tx, step.recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    publish_recipe(&state, step.recipe_id, team.id).await;
    Ok(StatusCode::NO_CONTENT)
}
