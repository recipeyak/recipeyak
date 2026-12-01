mod ably;
mod algolia;

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(ably::retrieve_view))
        .routes(routes!(algolia::retrieve_view))
}
