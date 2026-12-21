mod create;
mod delete;
mod update;

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;
use crate::error::ApiError;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create::create_view))
        .routes(routes!(update::update_view, delete::delete_view))
}

/// Upload ids come as strings. Django 500s on ones that aren't numbers.
fn parse_upload_ids(ids: &[String]) -> Result<Vec<i32>, ApiError> {
    ids.iter()
        .map(|id| {
            id.parse()
                .map_err(|_| ApiError::validation(format!("invalid upload id {id:?}")))
        })
        .collect()
}
