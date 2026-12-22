//! Django also allows sections on the user's unselected teams, and 403s on
//! other teams'. These use the selected team and 404, like ingredients and
//! steps.

mod create;
mod delete;
mod update;

use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(create::create_view))
        .routes(routes!(update::update_view, delete::delete_view))
}
