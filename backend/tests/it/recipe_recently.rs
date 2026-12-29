//! GET /api/v1/recipes/recently_viewed

use crate::common::{Setup, create_account, create_recipe, execute, set_primary_image, setup};
use serde_json::{Value, json};

async fn view(db: &crate::common::TestDb, user_id: i32, recipe_id: i32, minutes_ago: i32) {
    execute(
        db,
        "INSERT INTO recipe_view (recipe_id, user_id, count, created, modified, last_visited_at)
         VALUES ($1, $2, 1, now(), now(), now() - make_interval(mins => $3))",
        &[&recipe_id, &user_id, &minutes_ago],
    )
    .await;
}

fn ids(body: &Value) -> Vec<i64> {
    body.as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_i64().unwrap())
        .collect()
}

#[tokio::test]
async fn recently_viewed_is_the_users_last_six_in_the_team() {
    let Setup { db, account, app } = setup().await;
    let mut recipes = Vec::new();
    for i in 0..7 {
        let id = create_recipe(&db, account.team_id, &format!("Recipe {i}")).await;
        view(&db, account.user_id, id, 10 * i).await;
        recipes.push(id);
    }
    let other = create_account(&db, "bob@example.com").await;
    // someone else's view, and the user's view of another team's recipe
    view(&db, other.user_id, recipes[6], 0).await;
    let other_recipe = create_recipe(&db, other.team_id, "Secret").await;
    view(&db, account.user_id, other_recipe, 0).await;
    let image_id = set_primary_image(&db, recipes[0], "1/a/IMG 1.jpg").await;

    let body = app.get("/api/v1/recipes/recently_viewed").await.json();

    let expected: Vec<i64> = recipes[..6].iter().map(|&id| id.into()).collect();
    assert_eq!(ids(&body), expected);
    assert_eq!(
        body[0]["primaryImage"],
        json!({"id": image_id, "url": "https://images.test/1/a/IMG%201.jpg", "backgroundUrl": null})
    );
    assert_eq!(body[1]["primaryImage"], json!(null));
}
