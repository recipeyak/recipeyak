use axum::extract::Request;
use axum::http::{HeaderMap, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;

/// Rejects writes sent by other sites' pages, including our own subdomains.
///
/// The session cookie's `SameSite` doesn't cover logging in, which has no
/// cookie yet, so another site could log a visitor in to its own account.
pub async fn reject_cross_origin_writes(request: Request, next: Next) -> Response {
    if !request.method().is_safe() && is_cross_origin(request.headers()) {
        return ApiError::forbidden(
            "cross_origin_request",
            "Requests from other sites aren't allowed.",
        )
        .into_response();
    }
    next.run(request).await
}

/// Only browsers send these headers, so requests without them are allowed.
fn is_cross_origin(headers: &HeaderMap) -> bool {
    if let Some(site) = headers.get("sec-fetch-site") {
        // "none" is for requests the user started, not a page.
        return site != "same-origin" && site != "none";
    }
    // Older browsers, and development over plain HTTP.
    let Some(origin) = headers.get(header::ORIGIN) else {
        return false;
    };
    let origin_host = origin
        .to_str()
        .ok()
        .and_then(|origin| origin.split_once("://"))
        .map(|(_, host)| host.as_bytes());
    origin_host != headers.get(header::HOST).map(|host| host.as_bytes())
}
