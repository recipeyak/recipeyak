mod create;
mod delete;
mod invite_create;
mod invite_respond;
mod invites;
mod list;
mod member_delete;
mod member_update;
mod members;
mod retrieve;
mod update;

use cornucopia::client::{GenericClient, Params as _};
use cornucopia::queries::membership::{IsTeamAdminParams, is_team_admin};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list_view, create::create_view))
        .routes(routes!(
            retrieve::retrieve_view,
            update::update_view,
            delete::delete_view
        ))
        .routes(routes!(members::members_view))
        .routes(routes!(
            member_update::member_update_view,
            member_delete::member_delete_view
        ))
        .routes(routes!(invites::invites_view))
        .routes(routes!(invite_create::invite_create_view))
        .routes(routes!(invite_respond::accept_view))
        .routes(routes!(invite_respond::decline_view))
}

/// `is_team_admin`, for routes without the team in the path. Others take a
/// `TeamAdmin`.
async fn is_admin(db: &impl GenericClient, team_id: i32, user_id: i32) -> Result<bool, ApiError> {
    Ok(is_team_admin()
        .params(db, &IsTeamAdminParams { team_id, user_id })
        .one()
        .await?)
}
