mod invites;
mod list;
mod members;
mod retrieve;

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list::list_view))
        .routes(routes!(retrieve::retrieve_view))
        .routes(routes!(members::members_view))
        .routes(routes!(invites::invites_view))
}
