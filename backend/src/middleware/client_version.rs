use axum::extract::Request;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::error::ApiError;

pub const API_VERSION: u32 = 1;

const UNVERSIONED_CLIENT: u32 = 1;

pub async fn reject_outdated_clients(request: Request, next: Next) -> Response {
    if request.method() == Method::GET && is_outdated(request.headers(), API_VERSION) {
        return ApiError::Api {
            code: "client_outdated",
            message: "Reload the page to get the latest version.",
            status: StatusCode::SERVICE_UNAVAILABLE,
        }
        .into_response();
    }
    next.run(request).await
}

fn is_outdated(headers: &HeaderMap, api_version: u32) -> bool {
    client_version(headers).is_some_and(|version| version < api_version)
}

fn client_version(headers: &HeaderMap) -> Option<u32> {
    if let Some(version) = headers.get("x-client-version") {
        return version.to_str().ok()?.parse().ok();
    }
    let is_page_request = headers
        .get("sec-fetch-site")
        .is_some_and(|site| site == "same-origin")
        && headers
            .get("sec-fetch-mode")
            .is_some_and(|mode| mode == "cors");
    is_page_request.then_some(UNVERSIONED_CLIENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    fn headers(values: &[(&'static str, &'static str)]) -> HeaderMap {
        values
            .iter()
            .map(|&(name, value)| (name.parse().unwrap(), HeaderValue::from_static(value)))
            .collect()
    }

    #[test]
    fn older_versions_are_outdated() {
        assert!(is_outdated(&headers(&[("x-client-version", "2")]), 3));
        assert!(!is_outdated(&headers(&[("x-client-version", "3")]), 3));
        assert!(!is_outdated(&headers(&[("x-client-version", "4")]), 3));
    }

    #[test]
    fn pages_from_before_versioning_are_outdated_after_the_first_bump() {
        let page = headers(&[
            ("sec-fetch-site", "same-origin"),
            ("sec-fetch-mode", "cors"),
        ]);
        assert!(!is_outdated(&page, 1));
        assert!(is_outdated(&page, 2));
    }

    #[test]
    fn requests_that_are_not_from_our_pages_are_never_outdated() {
        for values in [
            headers(&[]),
            headers(&[("sec-fetch-site", "none"), ("sec-fetch-mode", "navigate")]),
            headers(&[
                ("sec-fetch-site", "same-origin"),
                ("sec-fetch-mode", "no-cors"),
            ]),
            headers(&[
                ("sec-fetch-site", "same-origin"),
                ("sec-fetch-mode", "navigate"),
            ]),
        ] {
            assert!(!is_outdated(&values, 100), "{values:?}");
        }
    }
}
