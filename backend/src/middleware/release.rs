use axum::extract::{Request, State};
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;

use crate::AppState;

pub async fn release(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;
    if let Some(release) = &state.config.release
        && let Ok(value) = HeaderValue::from_str(release)
    {
        response.headers_mut().insert("x-release", value);
    }
    response
}
