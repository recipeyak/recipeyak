//! Port of `recipeyak.api.section_create_view`.
//!
//! POST /api/v1/recipes/{recipe_id}/sections

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::section::{
    InsertSectionParams, insert_section, last_ingredient_position, last_section_position,
    recipe_team,
};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::ordering::{FIRST_POSITION, position_after};
use crate::realtime::publish_recipe;
use crate::recipe_change::{ChangeType, record_change};
use crate::serializers::recipe::Section;
use crate::versioning::save_recipe_version;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct SectionCreateParams {
    /// Defaults to after the last section, or the last ingredient if there are no sections.
    #[serde(default)]
    #[schema(required = false)]
    position: Option<String>,
    title: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/recipes/{recipe_id}/sections",
    operation_id = "SectionCreate",
    params(("recipe_id" = i32, Path)),
    request_body = SectionCreateParams,
    responses((status = 200, description = "Successful response.", body = Section)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    mut db: Db,
    Path(recipe_id): Path<i32>,
    Json(SectionCreateParams { position, title }): Json<SectionCreateParams>,
) -> Result<Json<Section>, ApiError> {
    let tx = db.transaction().await?;
    let team_id = recipe_team()
        .bind(&tx, &recipe_id)
        .opt()
        .await?
        .or_not_found()?;
    super::check_access(&tx, team_id, user.id, super::no_access()).await?;

    record_change(
        &tx,
        recipe_id,
        user.id,
        ChangeType::SectionCreate,
        "",
        title.as_str(),
    )
    .await?;
    let position = match position {
        Some(position) => position,
        None => {
            // `last_section or last_ingredient`: the last ingredient only
            // counts when there are no sections.
            let last = match last_section_position().bind(&tx, &recipe_id).one().await? {
                Some(position) => Some(position),
                None => {
                    last_ingredient_position()
                        .bind(&tx, &recipe_id)
                        .one()
                        .await?
                }
            };
            last.map_or_else(|| FIRST_POSITION.to_owned(), |p| position_after(&p))
        }
    };
    let section = insert_section()
        .params(
            &tx,
            &InsertSectionParams {
                recipe_id,
                title,
                position,
            },
        )
        .one()
        .await?;
    save_recipe_version(&tx, recipe_id, Some(user.id), None).await?;
    tx.commit().await?;

    if let Some(team_id) = team_id {
        publish_recipe(&state, recipe_id, team_id).await;
    }
    Ok(Json(super::serialize(section)))
}
