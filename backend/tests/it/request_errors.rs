//! Bad request bodies and path params get Django's error responses.

use crate::common::{Setup, setup};
use axum::http::StatusCode;
use serde_json::json;

#[tokio::test]
async fn invalid_body_is_validation_error() {
    let Setup { app, .. } = setup().await;

    for body in [json!({}), json!({"name": 1}), json!({"name": "a", "x": 1})] {
        let response = app.post("/api/v1/calendars/", body.clone()).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(response.json()["error"]["code"], "validation_error");
    }

    let response = app
        .post_raw("/api/v1/calendars/", Some("application/json"), "{")
        .await;
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "validation_error");
}

#[tokio::test]
async fn body_is_parsed_without_content_type() {
    let Setup { app, .. } = setup().await;

    let response = app
        .post_raw("/api/v1/calendars/", None, r#"{"name": "Lunches"}"#)
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["name"], "Lunches");
}

#[tokio::test]
async fn non_integer_path_param_is_not_found() {
    let Setup { app, .. } = setup().await;

    let response = app
        .patch("/api/v1/calendar/abc/", json!({"on": "2026-10-09"}))
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn outdated_client_is_told_to_reload() {
    let Setup { app, .. } = setup().await;

    let app = app.with_header("x-client-version", "0");
    let response = app.get("/api/v1/user/").await;

    assert_eq!(response.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(response.json()["error"]["code"], "client_outdated");
}

#[tokio::test]
async fn outdated_client_can_still_save() {
    let Setup { app, .. } = setup().await;

    let app = app.with_header("x-client-version", "0");
    let response = app
        .post("/api/v1/calendars/", json!({"name": "Lunches"}))
        .await;

    assert_eq!(response.status, StatusCode::OK);
}

#[tokio::test]
async fn responses_have_the_release() {
    let Setup { app, .. } = setup().await;

    let response = app.get("/api/v1/user/").await;

    assert_eq!(response.headers["x-release"], "abc123");
}
