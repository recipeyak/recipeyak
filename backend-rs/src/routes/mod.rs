//! Routes that are part of the UI's API and included in the OpenAPI schema.
//! Each area registers its own handlers in its `router()`.

pub mod auth;
pub mod calendar;
pub mod recipe;
pub mod session;
pub mod shopping_list;
pub mod team;
pub mod upload;
pub mod user;

use utoipa_axum::router::OpenApiRouter;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(auth::router())
        .merge(calendar::router())
        .merge(recipe::router())
        .merge(session::router())
        .merge(shopping_list::router())
        .merge(team::router())
        .merge(upload::router())
        .merge(user::router())
}
