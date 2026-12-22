//! POST /api/v1/recipes/{recipe_id}/steps/
//! PATCH /api/v1/steps/{step_id}/
//! DELETE /api/v1/steps/{step_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, assert_recipe_published, count, create_account, create_recipe, insert_step,
    recipe_changes, recipe_version_count, setup,
};
use serde_json::json;

#[tokio::test]
async fn creates_step() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/steps/"),
            json!({"text": " Combine and mix well. ", "position": "b"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["text"], "Combine and mix well.");
    assert_eq!(body["position"], "b");
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [(
            "STEP_CREATE".into(),
            String::new(),
            "Combine and mix well.".into()
        )]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn updates_step() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let step_id = insert_step(&db, recipe_id, "Garnish.", "a").await;

    let response = app
        .patch(
            &format!("/api/v1/steps/{step_id}/"),
            json!({"text": " Garnish with chives. "}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        response.json(),
        json!({"id": step_id, "text": "Garnish with chives.", "position": "a"})
    );
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [(
            "STEP_UPDATE".into(),
            "Garnish.".into(),
            "Garnish with chives.".into()
        )]
    );
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn deletes_step() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let step_id = insert_step(&db, recipe_id, "Garnish.", "a").await;

    let response = app.delete(&format!("/api/v1/steps/{step_id}/")).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(count(&db, "SELECT count(*) FROM core_step", &[]).await, 0);
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [("STEP_DELETE".into(), "Garnish.".into(), String::new())]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn other_teams_steps_are_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;
    let step_id = insert_step(&db, recipe_id, "Garnish.", "a").await;

    let create = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/steps/"),
            json!({"text": "Mine", "position": "b"}),
        )
        .await;
    let update = app
        .patch(
            &format!("/api/v1/steps/{step_id}/"),
            json!({"text": "Mine"}),
        )
        .await;
    let delete = app.delete(&format!("/api/v1/steps/{step_id}/")).await;

    assert_eq!(create.status, StatusCode::NOT_FOUND);
    assert_eq!(update.status, StatusCode::NOT_FOUND);
    assert_eq!(delete.status, StatusCode::NOT_FOUND);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM core_step WHERE text = 'Garnish.'",
            &[]
        )
        .await,
        1
    );
    assert_eq!(count(&db, "SELECT count(*) FROM core_step", &[]).await, 1);
}
