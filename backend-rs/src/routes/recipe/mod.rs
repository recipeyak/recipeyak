mod cook_checklist;
mod recently;
mod retrieve;

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(retrieve::retrieve_view))
        .routes(routes!(recently::recently_viewed_view))
        .routes(routes!(recently::recently_created_view))
        .routes(routes!(cook_checklist::retrieve_view))
}
