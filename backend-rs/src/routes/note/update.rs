//! Port of `recipeyak.api.note_update_view`.
//!
//! PATCH /api/v1/notes/{note_id}/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::note::{
    AttachUploadsParams, TeamNoteParams, UpdateNoteTextParams, attach_uploads, detach_uploads,
    team_note, touch_note, update_note_text,
};
use serde::Deserialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::realtime::publish_recipe;
use crate::serializers::note::Note;
use crate::versioning::save_note_version;

/// Fields left out, `null` or empty are unchanged.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct NoteUpdateParams {
    #[serde(default)]
    #[schema(required = false)]
    text: Option<String>,
    /// Replaces the note's attachments with these of the user's uploads.
    #[serde(default)]
    #[schema(required = false)]
    attachment_upload_ids: Option<Vec<String>>,
}

#[utoipa::path(
    patch,
    path = "/api/v1/notes/{note_id}/",
    operation_id = "NoteUpdate",
    params(("note_id" = String, Path)),
    request_body = NoteUpdateParams,
    responses((status = 200, description = "Successful response.", body = Note)),
)]
pub async fn update_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    mut db: Db,
    Path(note_id): Path<i32>,
    Json(params): Json<NoteUpdateParams>,
) -> Result<Json<Note>, ApiError> {
    let text = params.text.filter(|text| !text.is_empty());
    let upload_ids = params
        .attachment_upload_ids
        .filter(|ids| !ids.is_empty())
        .map(|ids| {
            ids.iter()
                .map(|id| id.parse())
                .collect::<Result<Vec<i32>, _>>()
        })
        .transpose()?;

    let note = team_note()
        .params(
            &db,
            &TeamNoteParams {
                id: note_id,
                team_id: team.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    if note.created_by_id != user.id {
        return Err(ApiError::forbidden(
            "missing_perms",
            "Only the note's author is allowed to update the note.",
        ));
    }

    let tx = db.transaction().await?;
    // Unlike recipes, the version is the note before the change.
    save_note_version(&tx, note_id, user.id).await?;
    match text {
        Some(text) => {
            update_note_text()
                .params(&tx, &UpdateNoteTextParams { text, id: note_id })
                .await?;
        }
        None => {
            touch_note().bind(&tx, &note_id).await?;
        }
    }
    if let Some(upload_ids) = upload_ids {
        detach_uploads().bind(&tx, &note_id).await?;
        attach_uploads()
            .params(
                &tx,
                &AttachUploadsParams {
                    note_id,
                    upload_ids: &upload_ids,
                    user_id: user.id,
                },
            )
            .await?;
    }
    tx.commit().await?;

    publish_recipe(&state, note.recipe_id, team.id).await;

    let note = Note::load(
        &db,
        &state.config.storage_url,
        note_id,
        note.primary_image_id,
    )
    .await?;
    Ok(Json(note))
}
