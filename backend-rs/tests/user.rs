//! GET /api/v1/user/ and /api/v1/user/{user_id}/

mod common;

use axum::http::StatusCode;
use common::{Setup, add_member, create_account, create_user, execute, setup};
use serde_json::json;

#[tokio::test]
async fn returns_current_user() {
    let Setup { db, account, app } = setup().await;
    execute(
        &db,
        "UPDATE core_myuser SET theme = 'dark_dimmed', theme_mode = 'sync_with_system' WHERE id = $1",
        &[&account.user_id],
    )
    .await;

    let response = app.get("/api/v1/user/").await;

    assert_eq!(
        response.json(),
        json!({
            "id": account.user_id,
            "name": "alice@example.com",
            "avatar_url": "/avatar/c160f8cc69a4f0bf2b0362752353d060?d=identicon&r=g",
            "email": "alice@example.com",
            "theme_day": "dark_dimmed",
            "theme_night": "dark",
            "theme_mode": "sync_with_system",
            "schedule_team": account.team_id,
            "calendar_id": account.calendar_id,
        })
    );
}

#[tokio::test]
async fn returns_teammate_with_stats_and_activity() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;
    add_member(&db, account.team_id, bob).await;
    execute(
        &db,
        "UPDATE core_myuser SET name = 'Bob' WHERE id = $1",
        &[&bob],
    )
    .await;
    let recipe_id = common::create_recipe(&db, account.team_id, "Pancakes").await;
    execute(
        &db,
        "INSERT INTO timeline_event (recipe_id, action, created_by_id, created, modified)
         VALUES ($1, 'created', $2, now(), now())",
        &[&recipe_id, &bob],
    )
    .await;

    let response = app.get(&format!("/api/v1/user/{bob}/")).await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["name"], "Bob");
    assert_eq!(
        body["stats"],
        json!({"recipesAdd": 1, "recipesArchived": 0, "scheduled": 0, "comments": 0, "photos": 0, "primaryPhotos": 0})
    );
    assert_eq!(body["activity"][0]["type"], "recipe_create");
    assert_eq!(body["activity"][0]["recipe_name"], "Pancakes");
    assert_eq!(body["activity"][0]["note_id"], -1);
}

#[tokio::test]
async fn user_without_shared_team_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let stranger = create_account(&db, "bob@example.com").await;

    for uri in [
        format!("/api/v1/user/{}/", stranger.user_id),
        "/api/v1/user/999999/".into(),
        "/api/v1/user/abc/".into(),
    ] {
        assert_eq!(app.get(&uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}
