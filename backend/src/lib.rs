mod auth;
pub mod config;
pub mod db;
pub mod email;
mod error;
mod extract;
mod ical;
pub mod ingredients;
pub mod jobs;
mod middleware;
pub mod migrations;
mod ordering;
pub mod pages;
mod random;
mod realtime;
mod recipe_change;
mod routes;
pub mod scrape;
mod serializers;
mod slug;
pub mod storage;
mod turnstile;
// Public so tests can reach it until the recipe and note writes use it.
mod urls;
mod user_agent;
pub mod versioning;

use std::sync::Arc;
use std::time::Duration;

use crate::db::DbPool;
use axum::Router;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use sentry::integrations::tower::{NewSentryLayer, SentryHttpLayer};
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::{DefaultOnFailure, DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::config::Config;
use crate::email::Mailer;

pub use auth::session::sha256_hex;

#[derive(Clone)]
pub struct AppState {
    pub pool: DbPool,
    pub config: Arc<Config>,
    pub http: reqwest::Client,
    pub mailer: Mailer,
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    let (_, mut api) = routes::router().split_for_parts();
    api.info = utoipa::openapi::Info::new("RecipeYak API", "1.0.0");
    api
}

pub fn redact_sentry_event(
    mut event: sentry::protocol::Event<'static>,
) -> Option<sentry::protocol::Event<'static>> {
    if let Some(request) = &mut event.request {
        redact_sentry_request(request);
    }
    Some(event)
}

pub fn redact_sentry_request(request: &mut sentry::protocol::Request) {
    if request.cookies.is_some() {
        request.cookies = Some("[Filtered]".to_owned());
    }
    if let Some(url) = &mut request.url
        && let Some(redacted) = redact_ical_secret(url.path())
    {
        url.set_path(&redacted);
    }
    for (name, value) in &mut request.headers {
        if is_sensitive_header(name) {
            *value = "[Filtered]".to_owned();
        } else if name.eq_ignore_ascii_case("referer")
            && let Some(redacted) = redact_ical_secret(value)
        {
            *value = redacted;
        }
    }
}

pub(crate) fn redact_ical_secret(input: &str) -> Option<String> {
    let idx = input.find("/ical/")?;
    let secret_start = idx + "/ical/".len();
    let rest = &input[secret_start..];
    let secret_len = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    if secret_len == 0 {
        return None;
    }
    let mut redacted = String::with_capacity(input.len());
    redacted.push_str(&input[..secret_start]);
    redacted.push_str("REDACTED");
    redacted.push_str(&rest[secret_len..]);
    Some(redacted)
}

fn is_sensitive_header(name: &str) -> bool {
    name.eq_ignore_ascii_case("cookie")
        || name.eq_ignore_ascii_case("set-cookie")
        || name.eq_ignore_ascii_case("authorization")
        || name.eq_ignore_ascii_case("proxy-authorization")
}

pub fn app(state: AppState) -> Router {
    let (api, _) = routes::router().split_for_parts();
    api.merge(pages::router())
        .route("/healthz", get(|| async { "OK" }))
        .route("/readiness", get(readiness))
        .fallback(|| async { StatusCode::NOT_FOUND })
        // Innermost so the timeout response still gets the headers and
        // tracing below.
        .layer(TimeoutLayer::with_status_code(
            StatusCode::SERVICE_UNAVAILABLE,
            Duration::from_secs(30),
        ))
        // TimeoutLayer doesn't log, and nothing else returns a 503, so this
        // is what reports timeouts to Sentry.
        .layer(axum::middleware::map_response(|response: Response| async {
            if response.status() == StatusCode::SERVICE_UNAVAILABLE {
                tracing::error!("request timed out");
            }
            response
        }))
        .layer(axum::middleware::from_fn(
            middleware::reject_cross_origin_writes,
        ))
        .layer(axum::middleware::from_fn(middleware::vary_cookie))
        .layer(axum::middleware::from_fn(middleware::security))
        .layer(axum::middleware::from_fn(middleware::no_cache))
        .layer(axum::middleware::from_fn(middleware::server_timing))
        .layer(axum::middleware::from_fn(middleware::trace_id))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &axum::extract::Request| {
                    let request_id = request
                        .headers()
                        .get("x-request-id")
                        .and_then(|v| v.to_str().ok());
                    let uri = request.uri().to_string();
                    let uri = redact_ical_secret(&uri).unwrap_or(uri);
                    tracing::info_span!(
                        "request",
                        method = %request.method(),
                        uri = %uri,
                        version = ?request.version(),
                        request_id,
                        trace_id = tracing::field::Empty,
                    )
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO))
                // Errors are logged where they happen, so a failure here would
                // be a duplicate Sentry issue. WARN keeps it as a breadcrumb.
                .on_failure(DefaultOnFailure::new().level(Level::WARN)),
        )
        // Outermost so the request spans above are children of the Sentry
        // transaction. Layers apply bottom-up: bind a hub per request, then
        // start the transaction.
        .layer(SentryHttpLayer::new().enable_transaction())
        .layer(NewSentryLayer::new_from_top())
        .with_state(state)
}

async fn readiness(State(state): State<AppState>) -> Response {
    let result = async {
        let client = state.pool.untraced().get().await?;
        client.query_one("SELECT 1", &[]).await?;
        Ok::<_, Box<dyn std::error::Error>>(())
    };
    match result.await {
        Ok(_) => "OK".into_response(),
        Err(err) => {
            tracing::error!(error = %err, "could not connect to postgres");
            // ReadinessError.PG_CANNOT_CONNECT
            (StatusCode::INTERNAL_SERVER_ERROR, "2").into_response()
        }
    }
}
