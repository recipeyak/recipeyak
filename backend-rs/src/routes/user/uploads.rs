//! Port of `recipeyak.api.user_uploads_list_view`: the photos a user attached
//! to notes on the team's recipes.
//!
//! GET /api/v1/user/{user_id}/uploads/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::upload::{UserUploadsParams, user_uploads};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::team::Team;
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::routes::user::require_team_connection;
use crate::urls::public_url;

#[derive(Serialize, ToSchema)]
pub struct UserUploadsList {
    uploads: Vec<UserUpload>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct UserUpload {
    id: i32,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
    content_type: String,
    note: UploadNote,
}

#[derive(Serialize, ToSchema)]
struct UploadNote {
    id: i32,
    recipe: UploadRecipe,
}

#[derive(Serialize, ToSchema)]
struct UploadRecipe {
    id: i32,
    name: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/user/{user_id}/uploads/",
    operation_id = "UserUploadsList",
    params(("user_id" = String, Path)),
    responses((status = 200, description = "Successful response.", body = UserUploadsList)),
)]
pub async fn uploads_view(
    State(state): State<AppState>,
    user: User,
    team: Team,
    db: Db,
    Path(user_id): Path<i32>,
) -> Result<Json<UserUploadsList>, ApiError> {
    require_team_connection(&db, user_id, user.id).await?;
    let storage_url = &state.config.storage_url;
    let uploads = user_uploads()
        .params(
            &db,
            &UserUploadsParams {
                user_id,
                team_id: team.id,
            },
        )
        .all()
        .await?
        .into_iter()
        .map(|row| UserUpload {
            id: row.id,
            url: public_url(storage_url, &row.key),
            background_url: row.background_url,
            content_type: row.content_type,
            note: UploadNote {
                id: row.note_id,
                recipe: UploadRecipe {
                    id: row.recipe_id,
                    name: row.recipe_name,
                },
            },
        })
        .collect();
    Ok(Json(UserUploadsList { uploads }))
}
