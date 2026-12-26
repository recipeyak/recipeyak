//! POST /api/v1/recipes/{recipe_id}/view
//! POST /api/v1/cook-checklist/{recipe_id}/

use crate::common::{
    Setup, create_account, create_recipe, execute, insert_ingredient, query_one, setup,
};
use axum::http::StatusCode;
use serde_json::json;

async fn view_count(db: &crate::common::TestDb, recipe_id: i32, user_id: i32) -> i32 {
    query_one(
        db,
        "SELECT count FROM recipe_view WHERE recipe_id = $1 AND user_id = $2",
        &[&recipe_id, &user_id],
    )
    .await
    .get(0)
}

#[tokio::test]
async fn records_view_at_most_once_an_hour() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let uri = format!("/api/v1/recipes/{recipe_id}/view");

    let response = app.post(&uri, json!({})).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(view_count(&db, recipe_id, account.user_id).await, 1);

    app.post(&uri, json!({})).await;
    assert_eq!(view_count(&db, recipe_id, account.user_id).await, 1);

    execute(
        &db,
        "UPDATE recipe_view SET last_visited_at = now() - interval '2 hours'",
        &[],
    )
    .await;
    app.post(&uri, json!({})).await;
    assert_eq!(view_count(&db, recipe_id, account.user_id).await, 2);
}

#[tokio::test]
async fn viewing_other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;

    let response = app
        .post(&format!("/api/v1/recipes/{recipe_id}/view"), json!({}))
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn checks_and_unchecks_ingredient() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let ingredient_id = insert_ingredient(&db, recipe_id, "1 cup", "flour", "a").await;
    let uri = format!("/api/v1/cook-checklist/{recipe_id}/");

    let response = app
        .post(
            &uri,
            json!({"ingredient_id": ingredient_id, "checked": true}),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        response.json(),
        json!({"ingredient_id": ingredient_id, "checked": true})
    );
    app.post(
        &uri,
        json!({"ingredient_id": ingredient_id, "checked": false}),
    )
    .await;

    let checklist = app.get(&uri).await.json();
    assert_eq!(checklist, json!({ingredient_id.to_string(): false}));
    let published = app.ably.published();
    assert_eq!(published.len(), 2);
    assert_eq!(
        published[1].path,
        format!(
            "/channels/team:{}:cook_checklist:{recipe_id}/messages",
            account.team_id
        )
    );
    assert_eq!(published[1].name, "checkmark_updated");
    assert_eq!(
        published[1].data,
        json!({"ingredientId": ingredient_id, "checked": false})
    );
}

#[tokio::test]
async fn checking_other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;
    let ingredient_id = insert_ingredient(&db, recipe_id, "1 cup", "flour", "a").await;

    let response = app
        .post(
            &format!("/api/v1/cook-checklist/{recipe_id}/"),
            json!({"ingredient_id": ingredient_id, "checked": true}),
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert!(app.ably.published().is_empty());
}
