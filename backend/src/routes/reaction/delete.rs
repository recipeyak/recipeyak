//! Port of `recipeyak.api.reaction_delete_view`.
//!
//! DELETE /api/v1/reactions/{reaction_id}/

use axum::extract::State;
use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::note::{DeleteReactionParams, delete_reaction};

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Path;
use crate::extract::user::User;
use crate::realtime::publish_recipe;

#[utoipa::path(
    delete,
    path = "/api/v1/reactions/{reaction_id}/",
    operation_id = "ReactionDelete",
    params(("reaction_id" = String, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
    Path(reaction_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    // Like Django, any of the user's reactions, on any team. Deleting a
    // missing one, or someone else's, is a no-op.
    let deleted = delete_reaction()
        .params(
            &db,
            &DeleteReactionParams {
                id: reaction_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?;
    if let Some(deleted) = deleted
        && let Some(team_id) = deleted.team_id
    {
        publish_recipe(&state, deleted.recipe_id, team_id).await;
    }
    Ok(StatusCode::NO_CONTENT)
}
