mod retrieve;
mod retrieve_by_id;

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(retrieve::retrieve_view))
        .routes(routes!(retrieve_by_id::retrieve_by_id_view))
}
