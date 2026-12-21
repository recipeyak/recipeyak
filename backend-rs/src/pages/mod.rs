//! Routes outside the API, which aren't in the OpenAPI schema.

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
];

pub fn router() -> Router<AppState> {
    Router::new()
        .route(ical::TEAM_PATH, get(ical::team_view))
        .route(ical::CALENDAR_PATH, get(ical::calendar_view))
}
