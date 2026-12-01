//! Routes outside the API, which aren't in the OpenAPI schema.

mod bot_recipe;
mod export;
mod ical;

use axum::Router;
use axum::routing::get;

use crate::AppState;

/// Every page route, for `tests/routing.rs` to check nginx against, as
/// `(method, path)`. axum answers HEAD for each GET.
pub const ROUTES: &[(&str, &str)] = &[
    ("GET", ical::TEAM_PATH),
    ("HEAD", ical::TEAM_PATH),
    ("GET", ical::CALENDAR_PATH),
    ("HEAD", ical::CALENDAR_PATH),
    ("GET", "/api/v1/bot-recipes/{recipe_id}"),
    ("GET", "/api/v1/bot-recipes/{recipe_id}-some-slug"),
    ("GET", "/recipes.json"),
    ("GET", "/recipes.yaml"),
    ("GET", "/recipes.yml"),
    ("GET", "/recipes/{id}.json"),
    ("GET", "/recipes/{id}.yaml"),
    ("GET", "/recipes/{id}.yml"),
];

pub fn router() -> Router<AppState> {
    Router::new()
        .route(ical::TEAM_PATH, get(ical::team_view))
        .route(ical::CALENDAR_PATH, get(ical::calendar_view))
        .route(bot_recipe::PATH, get(bot_recipe::view))
        .route(export::ALL_PATHS[0], get(export::all_view))
        .route(export::ALL_PATHS[1], get(export::all_view))
        .route(export::ALL_PATHS[2], get(export::all_view))
        .route(export::ONE_PATH, get(export::one_view))
}
