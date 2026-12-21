//! Port of `recipeyak.api.section_update_view`.
//!
//! PATCH /api/v1/sections/{section_id}/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::section::{
    Section as SectionRow, UpdateSectionParams, section_with_team, update_section,
};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, record_change};
use crate::serializers::recipe::Section;
use crate::versioning::save_recipe_version;

/// Fields left out, or `null`, are unchanged.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SectionUpdateParams {
    #[serde(default)]
    #[schema(required = false)]
    position: Option<String>,
    #[serde(default)]
    #[schema(required = false)]
    title: Option<String>,
}

#[utoipa::path(
    patch,
    path = "/api/v1/sections/{section_id}/",
    operation_id = "SectionUpdate",
    params(("section_id" = i32, Path)),
    request_body = SectionUpdateParams,
    responses((status = 200, description = "Successful response.", body = Section)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    mut db: Db,
    Path(section_id): Path<i32>,
    Json(params): Json<SectionUpdateParams>,
) -> Result<Json<Section>, ApiError> {
    let tx = db.transaction().await?;
    let row = section_with_team()
        .bind(&tx, &section_id)
        .opt()
        .await?
        .or_not_found()?;
    super::check_access(&tx, row.team_id, user.id, super::no_access()).await?;

    // Django records the new title as `before` too; this keeps the old one.
    record_change(
        &tx,
        row.recipe_id,
        user.id,
        ChangeType::SectionUpdate,
        row.title.as_str(),
        params.title.clone().unwrap_or_default(),
    )
    .await?;
    let section = SectionRow {
        id: row.id,
        recipe_id: row.recipe_id,
        title: params.title.unwrap_or(row.title),
        position: params.position.unwrap_or(row.position),
    };
    update_section()
        .params(
            &tx,
            &UpdateSectionParams {
                title: &section.title,
                position: &section.position,
                id: section.id,
            },
        )
        .await?;
    save_recipe_version(&tx, section.recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    if let Some(team_id) = row.team_id {
        publish_recipe(&state, section.recipe_id, team_id).await;
    }
    Ok(Json(super::serialize(section)))
}
