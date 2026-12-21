//! Port of `recipeyak.api.section_delete_view`.
//!
//! DELETE /api/v1/sections/{section_id}/

use axum::extract::State;
use axum::http::StatusCode;
use cornucopia::queries::section::{delete_section, section_with_team};

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Path;
use crate::extract::user::User;
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, record_change};
use crate::versioning::save_recipe_version;

#[utoipa::path(
    delete,
    path = "/api/v1/sections/{section_id}/",
    operation_id = "SectionDelete",
    params(("section_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    State(state): State<AppState>,
    user: User,
    mut db: Db,
    Path(section_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    let tx = db.transaction().await?;
    let section = section_with_team()
        .bind(&tx, &section_id)
        .opt()
        .await?
        .or_not_found()?;
    super::check_access(
        &tx,
        section.team_id,
        user.id,
        ApiError::forbidden("forbidden", "You cannot delete this section."),
    )
    .await?;

    record_change(
        &tx,
        section.recipe_id,
        user.id,
        ChangeType::SectionDelete,
        section.title,
        "",
    )
    .await?;
    delete_section().bind(&tx, &section.id).await?;
    save_recipe_version(&tx, section.recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    if let Some(team_id) = section.team_id {
        publish_recipe(&state, section.recipe_id, team_id).await;
    }
    Ok(StatusCode::NO_CONTENT)
}
