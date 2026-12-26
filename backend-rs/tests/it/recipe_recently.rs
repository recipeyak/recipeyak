//! GET /api/v1/recipes/recently_viewed and /api/v1/recipes/recently_created

use crate::common::{
    Setup, create_account, create_recipe, execute, insert, set_primary_image, setup,
};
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

#[tokio::test]
async fn recently_created_is_the_teams_last_six_with_creator() {
    let Setup { db, account, app } = setup().await;
    let mut recipes = Vec::new();
    for i in 0..7 {
        let id = insert(
            &db,
            "INSERT INTO core_recipe (team_id, name, created, modified)
             VALUES ($1, $2, now() - make_interval(mins => $3), now()) RETURNING id",
            &[&account.team_id, &format!("Recipe {i}"), &(10 * i)],
        )
        .await;
        recipes.push(id);
    }
    execute(
        &db,
        "INSERT INTO timeline_event (recipe_id, action, created_by_id, created, modified)
         VALUES ($1, 'created', $2, now(), now())",
        &[&recipes[0], &account.user_id],
    )
    .await;
    let image_id = set_primary_image(&db, recipes[0], "1/a/100% rye #2.jpg").await;
    let other = create_account(&db, "bob@example.com").await;
    create_recipe(&db, other.team_id, "Secret").await;

    let body = app.get("/api/v1/recipes/recently_created").await.json();

    let expected: Vec<i64> = recipes[..6].iter().map(|&id| id.into()).collect();
    assert_eq!(ids(&body), expected);
    // escaped, where Django's query appends the key as-is
    assert_eq!(
        body[0]["primaryImage"],
        json!({"id": image_id, "url": "https://images.test/1/a/100%25%20rye%20%232.jpg", "backgroundUrl": null})
    );
    assert_eq!(
        body[0]["createdBy"],
        json!({
            "id": account.user_id,
            "name": "alice@example.com",
            "avatarUrl": "/avatar/c160f8cc69a4f0bf2b0362752353d060?d=identicon&r=g",
        })
    );
    assert_eq!(body[1]["createdBy"], json!(null));
}
