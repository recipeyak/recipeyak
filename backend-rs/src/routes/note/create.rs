//! Port of `recipeyak.api.note_create_view`.
//!
//! POST /api/v1/recipes/{recipe_id}/notes/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::note::{
    AttachUploadsParams, InsertNoteParams, attach_uploads, insert_note,
};
use cornucopia::queries::recipe::{TeamRecipeParams, team_recipe};
use serde::Deserialize;
use serde_with::{DisplayFromStr, serde_as};
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::realtime::publish_recipe;
use crate::serializers::note::Note;

#[serde_as]
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteCreateParams {
    text: String,
    /// The user's own uploads to attach. Others are ignored.
    #[serde_as(as = "Vec<DisplayFromStr>")]
    #[schema(value_type = Vec<String>)]
    attachment_upload_ids: Vec<i32>,
}

#[utoipa::path(
    post,
    path = "/api/v1/recipes/{recipe_id}/notes/",
    operation_id = "NoteCreate",
    params(("recipe_id" = i32, Path)),
    request_body = NoteCreateParams,
    responses((status = 200, description = "Successful response.", body = Note)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(recipe_id): Path<i32>,
    Json(params): Json<NoteCreateParams>,
) -> Result<Json<Note>, ApiError> {
    let recipe = team_recipe()
        .params(
            &db,
            &TeamRecipeParams {
                id: recipe_id,
                team_id: team.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;

    let tx = db.transaction().await?;
    let note_id = insert_note()
        .params(
            &tx,
            &InsertNoteParams {
                text: &params.text,
                user_id: user.id,
                recipe_id,
            },
        )
        .one()
        .await?;
    attach_uploads()
        .params(
            &tx,
            &AttachUploadsParams {
                note_id,
                upload_ids: &params.attachment_upload_ids,
                user_id: user.id,
            },
        )
        .await?;
    tx.commit().await?;

    publish_recipe(&state, recipe_id, team.id).await;

    let note = Note::load(
        &db,
        &state.config.storage_url,
        note_id,
        recipe.primary_image_id,
    )
    .await?;
    Ok(Json(note))
}
