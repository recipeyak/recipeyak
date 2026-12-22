//! Port of `recipeyak.api.reaction_create_view`.
//!
//! POST /api/v1/notes/{note_id}/reactions/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::note::{
    InsertReactionParams, TeamNoteParams, insert_reaction, reaction, team_note,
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
use crate::serializers::note::{Emoji, Reaction};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct ReactionCreateParams {
    r#type: Emoji,
}

#[utoipa::path(
    post,
    path = "/api/v1/notes/{note_id}/reactions/",
    operation_id = "ReactionCreate",
    params(("note_id" = String, Path)),
    request_body = ReactionCreateParams,
    responses((status = 200, description = "Successful response.", body = Reaction)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    db: Db,
    Path(note_id): Path<i32>,
    Json(ReactionCreateParams { r#type: emoji }): Json<ReactionCreateParams>,
) -> Result<Json<Reaction>, ApiError> {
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
    // Reacting with the same emoji again returns the existing reaction.
    let reaction_id = insert_reaction()
        .params(
            &db,
            &InsertReactionParams {
                emoji: emoji.as_str(),
                user_id: user.id,
                note_id,
            },
        )
        .one()
        .await?;
    let row = reaction().bind(&db, &reaction_id).one().await?;

    publish_recipe(&state, note.recipe_id, team.id).await;
    Ok(Json(Reaction::from_row(&state.config.storage_url, row)?))
}
