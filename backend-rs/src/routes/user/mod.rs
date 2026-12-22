mod comments;
mod delete;
mod retrieve;
mod retrieve_by_id;
mod update;
mod uploads;

pub use retrieve::CurrentUser;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use cornucopia::client::Params as _;
use cornucopia::queries::user::{HasTeamConnectionParams, has_team_connection};

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            retrieve::retrieve_view,
            update::update_view,
            delete::delete_view
        ))
        .routes(routes!(retrieve_by_id::retrieve_by_id_view))
        .routes(routes!(comments::comments_view))
        .routes(routes!(uploads::uploads_view))
}

/// `has_team_connection`: other users are only visible to their active
/// teammates, and are a 404 otherwise. Django's also counts invites.
async fn require_team_connection(db: &Db, user_id: i32, viewer_id: i32) -> Result<(), ApiError> {
    let connected = has_team_connection()
        .params(
            db,
            &HasTeamConnectionParams {
                user_a: user_id,
                user_b: viewer_id,
            },
        )
        .one()
        .await?;
    if connected {
        Ok(())
    } else {
        Err(ApiError::NotFound)
    }
}
