//! Port of `recipeyak.api.note_delete_view`.
//!
//! DELETE /api/v1/notes/{note_id}/

use axum::extract::State;
use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::note::{DeleteNoteParams, delete_note};

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Path;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::realtime::publish_recipe;

#[utoipa::path(
    delete,
    path = "/api/v1/notes/{note_id}/",
    operation_id = "NoteDelete",
    params(("note_id" = String, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    db: Db,
    Path(note_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    // Deleting a missing note, or someone else's, is a no-op like Django.
    let recipe_id = delete_note()
        .params(
            &db,
            &DeleteNoteParams {
                id: note_id,
                team_id: team.id,
                user_id: user.id,
            },
        )
        .opt()
        .await?;
    if let Some(recipe_id) = recipe_id {
        publish_recipe(&state, recipe_id, team.id).await;
    }
    Ok(StatusCode::NO_CONTENT)
}
