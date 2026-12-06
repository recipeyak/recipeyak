//! Port of `recipeyak.api.user_comments_list_view`: the notes a user wrote on
//! the team's recipes.
//!
//! GET /api/v1/user/{user_id}/comments/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::note::{UserNotesParams, user_notes};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::routes::user::require_team_connection;
use crate::serializers::note::Note;

#[derive(Serialize, ToSchema)]
pub struct UserCommentsList {
    comments: Vec<UserComment>,
}

#[derive(Serialize, ToSchema)]
struct UserComment {
    recipe: CommentRecipe,
    note: Note,
}

#[derive(Serialize, ToSchema)]
struct CommentRecipe {
    id: i32,
    name: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/user/{user_id}/comments/",
    operation_id = "UserCommentsList",
    params(("user_id" = String, Path)),
    responses((status = 200, description = "Successful response.", body = UserCommentsList)),
)]
pub async fn comments_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    db: Db,
    Path(user_id): Path<i32>,
) -> Result<Json<UserCommentsList>, ApiError> {
    require_team_connection(&db, user_id, user.id).await?;
    let rows = user_notes()
        .params(
            &db,
            &UserNotesParams {
                user_id,
                team_id: team.id,
            },
        )
        .all()
        .await?;
    let recipes: Vec<CommentRecipe> = rows
        .iter()
        .map(|row| CommentRecipe {
            id: row.recipe_id,
            name: row.recipe_name.clone(),
        })
        .collect();
    // Django passes `primary_image_id=0`, so no attachment is primary.
    let notes = Note::load_all(&db, &state.config.storage_url, rows, None).await?;
    let comments = recipes
        .into_iter()
        .zip(notes)
        .map(|(recipe, note)| UserComment { recipe, note })
        .collect();
    Ok(Json(UserCommentsList { comments }))
}
