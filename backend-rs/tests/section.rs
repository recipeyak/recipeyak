//! POST /api/v1/recipes/{recipe_id}/sections
//! PATCH /api/v1/sections/{section_id}/
//! DELETE /api/v1/sections/{section_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, add_member, assert_recipe_published, count, create_account, create_recipe,
    insert_ingredient, insert_section, recipe_changes, recipe_version_count, setup,
};
use serde_json::json;

async fn create_section(app: &common::TestApp, recipe_id: i32, body: serde_json::Value) -> String {
    let response = app
        .post(&format!("/api/v1/recipes/{recipe_id}/sections"), body)
        .await;
    assert_eq!(response.status, StatusCode::OK);
    response.json()["position"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn creates_section() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/sections"),
            json!({"title": "Batter", "position": "17.76"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert!(body["id"].is_i64());
    assert_eq!(body["title"], "Batter");
    assert_eq!(body["position"], "17.76");
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [("SECTION_CREATE".into(), String::new(), "Batter".into())]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn position_defaults_to_after_the_last_section_or_ingredient() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    // Nothing yet.
    let first = create_section(&app, recipe_id, json!({"title": "A"})).await;
    assert_eq!(first, "!");

    // The last section, even with ingredients after it.
    insert_ingredient(&db, recipe_id, "1", "egg", "z").await;
    let second = create_section(&app, recipe_id, json!({"title": "B"})).await;
    assert_eq!(second, "\"");

    // Only ingredients.
    let other_id = create_recipe(&db, account.team_id, "Waffles").await;
    insert_ingredient(&db, other_id, "1", "egg", "a").await;
    insert_ingredient(&db, other_id, "1", "milk", "b").await;
    let after_ingredient = create_section(&app, other_id, json!({"title": "C"})).await;
    assert_eq!(after_ingredient, "c");
}

#[tokio::test]
async fn sections_on_any_of_the_users_teams_are_accessible() {
    let Setup { db, account, app } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    add_member(&db, other.team_id, account.user_id).await;
    let recipe_id = create_recipe(&db, other.team_id, "Shared").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/sections"),
            json!({"title": "Batter"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_recipe_published(&app, other.team_id, recipe_id);
}

#[tokio::test]
async fn updates_section() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let section_id = insert_section(&db, recipe_id, "Batter", "88.0").await;

    let response = app
        .patch(
            &format!("/api/v1/sections/{section_id}/"),
            json!({"title": "Topping", "position": "123.0"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        response.json(),
        json!({"id": section_id, "title": "Topping", "position": "123.0"})
    );
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [("SECTION_UPDATE".into(), "Batter".into(), "Topping".into())]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn deletes_section() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let section_id = insert_section(&db, recipe_id, "Batter", "a").await;

    let response = app.delete(&format!("/api/v1/sections/{section_id}/")).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(
        count(&db, "SELECT count(*) FROM core_section", &[]).await,
        0
    );
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [("SECTION_DELETE".into(), "Batter".into(), String::new())]
    );
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn non_members_are_forbidden() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;
    let section_id = insert_section(&db, recipe_id, "Batter", "a").await;

    let create = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/sections"),
            json!({"title": "Mine"}),
        )
        .await;
    let update = app
        .patch(
            &format!("/api/v1/sections/{section_id}/"),
            json!({"title": "Mine"}),
        )
        .await;
    let delete = app.delete(&format!("/api/v1/sections/{section_id}/")).await;

    assert_eq!(create.status, StatusCode::FORBIDDEN);
    assert_eq!(create.json()["error"]["code"], "no_access");
    assert_eq!(update.status, StatusCode::FORBIDDEN);
    assert_eq!(update.json()["error"]["code"], "no_access");
    assert_eq!(delete.status, StatusCode::FORBIDDEN);
    assert_eq!(delete.json()["error"]["code"], "forbidden");
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM core_section WHERE title = 'Batter'",
            &[]
        )
        .await,
        1
    );
    assert!(recipe_changes(&db, recipe_id).await.is_empty());
}

#[tokio::test]
async fn missing_recipe_or_section_is_not_found() {
    let Setup { app, .. } = setup().await;

    let create = app
        .post("/api/v1/recipes/999/sections", json!({"title": "Batter"}))
        .await;
    let update = app
        .patch("/api/v1/sections/999/", json!({"title": "Batter"}))
        .await;
    let delete = app.delete("/api/v1/sections/999/").await;

    assert_eq!(create.status, StatusCode::NOT_FOUND);
    assert_eq!(update.status, StatusCode::NOT_FOUND);
    assert_eq!(delete.status, StatusCode::NOT_FOUND);
}
