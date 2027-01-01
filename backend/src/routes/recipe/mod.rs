mod cook_checklist;
mod create;
mod delete;
mod recently;
mod retrieve;
mod update;
mod view;

use axum::extract::DefaultBodyLimit;
use utoipa_axum::router::{OpenApiRouter, UtoipaMethodRouterExt};
use utoipa_axum::routes;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(
            retrieve::retrieve_view,
            update::update_view,
            delete::delete_view
        ))
        .routes(routes!(create::create_view).layer(DefaultBodyLimit::max(create::MAX_BODY)))
        .routes(routes!(view::view_create_view))
        .routes(routes!(recently::recently_viewed_view))
        .routes(routes!(recently::recently_created_view))
        .routes(routes!(
            cook_checklist::retrieve_view,
            cook_checklist::create_view
        ))
}
