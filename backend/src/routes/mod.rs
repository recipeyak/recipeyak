//! Routes that are part of the UI's API and included in the OpenAPI schema.
//! Each area registers its own handlers in its `router()`.

pub mod activity;
pub mod auth;
pub mod calendar;
pub mod ingredient;
pub mod note;
pub mod reaction;
pub mod recipe;
pub mod section;
pub mod session;
pub mod shopping_list;
pub mod step;
pub mod team;
pub mod upload;
pub mod user;

use utoipa_axum::router::OpenApiRouter;

use crate::AppState;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .merge(activity::router())
        .merge(auth::router())
        .merge(calendar::router())
        .merge(ingredient::router())
        .merge(note::router())
        .merge(reaction::router())
        .merge(recipe::router())
        .merge(section::router())
        .merge(session::router())
        .merge(shopping_list::router())
        .merge(step::router())
        .merge(team::router())
        .merge(upload::router())
        .merge(user::router())
}
