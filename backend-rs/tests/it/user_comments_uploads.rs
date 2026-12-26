//! GET /api/v1/user/{user_id}/comments/ and /api/v1/user/{user_id}/uploads/

use crate::common::{
    Setup, TestDb, create_account, create_recipe, insert, set_primary_image, setup,
};
use axum::http::StatusCode;
use serde_json::json;

async fn add_note(db: &TestDb, recipe_id: i32, user_id: i32, text: &str, age: &str) -> i32 {
    insert(
        db,
        "INSERT INTO core_note (recipe_id, text, created_by_id, created, modified)
         VALUES ($1, $2, $3, now() - $4::text::interval, now()) RETURNING id",
        &[&recipe_id, &text, &user_id, &age],
    )
    .await
}

async fn add_upload(
    db: &TestDb,
    user_id: i32,
    recipe_id: Option<i32>,
    note_id: Option<i32>,
    key: &str,
) -> i32 {
    insert(
        db,
        "INSERT INTO core_upload (bucket, key, content_type, completed, created_by_id, recipe_id, note_id, created, modified)
         VALUES ('b', $1, 'image/jpeg', true, $2, $3, $4, now(), now()) RETURNING id",
        &[&key, &user_id, &recipe_id, &note_id],
    )
    .await
}

#[tokio::test]
async fn comments_are_the_users_notes_on_team_recipes_newest_first() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let old = add_note(&db, recipe_id, account.user_id, "Old", "2 days").await;
    let new = add_note(&db, recipe_id, account.user_id, "New", "1 day").await;
    // the note's photo is the recipe's primary image, but not shown as primary
    let upload_id = add_upload(&db, account.user_id, Some(recipe_id), Some(new), "a.jpg").await;
    crate::common::execute(
        &db,
        "UPDATE core_recipe SET primary_image_id = $1 WHERE id = $2",
        &[&upload_id, &recipe_id],
    )
    .await;
    // another team's recipe
    let other = create_account(&db, "bob@example.com").await;
    let other_recipe = create_recipe(&db, other.team_id, "Secret").await;
    add_note(&db, other_recipe, account.user_id, "Elsewhere", "0 days").await;

    let body = app
        .get(&format!("/api/v1/user/{}/comments/", account.user_id))
        .await
        .json();

    let comments = body["comments"].as_array().unwrap();
    assert_eq!(comments.len(), 2);
    assert_eq!(
        comments[0]["recipe"],
        json!({"id": recipe_id, "name": "Pancakes"})
    );
    assert_eq!(comments[0]["note"]["id"], new.to_string());
    assert_eq!(comments[0]["note"]["attachments"][0]["isPrimary"], false);
    assert_eq!(comments[1]["note"]["id"], old.to_string());
}

#[tokio::test]
async fn uploads_are_the_users_note_photos_on_team_recipes() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = add_note(&db, recipe_id, account.user_id, "Look", "0 days").await;
    let upload_id = add_upload(
        &db,
        account.user_id,
        Some(recipe_id),
        Some(note_id),
        "1/a/IMG 1.jpg",
    )
    .await;
    // not on a note, or not on a recipe
    set_primary_image(&db, recipe_id, "primary.jpg").await;
    add_upload(&db, account.user_id, None, Some(note_id), "b.jpg").await;

    let body = app
        .get(&format!("/api/v1/user/{}/uploads/", account.user_id))
        .await
        .json();

    assert_eq!(
        body,
        json!({"uploads": [{
            "id": upload_id,
            "url": "https://images.test/1/a/IMG%201.jpg",
            "backgroundUrl": null,
            "contentType": "image/jpeg",
            "note": {"id": note_id, "recipe": {"id": recipe_id, "name": "Pancakes"}},
        }]})
    );
}

#[tokio::test]
async fn user_without_shared_team_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let stranger = create_account(&db, "bob@example.com").await;

    for list in ["comments", "uploads"] {
        let uri = format!("/api/v1/user/{}/{list}/", stranger.user_id);
        assert_eq!(app.get(&uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}
