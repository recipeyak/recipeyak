//! POST /api/v1/recipes/{recipe_id}/notes/
//! PATCH /api/v1/notes/{note_id}/
//! DELETE /api/v1/notes/{note_id}/

use crate::common::{
    Setup, add_member, assert_recipe_published, count, create_account, create_recipe, create_user,
    execute, insert_note, insert_reaction, insert_upload, query_one, set_primary_image, setup,
};
use axum::http::StatusCode;
use recipeyak::versioning::save_note_version;
use serde_json::json;

async fn note_upload_ids(db: &crate::common::TestDb, note_id: i32) -> Vec<i32> {
    let client = db.get().await.unwrap();
    client
        .query(
            "SELECT id FROM core_upload WHERE note_id = $1 ORDER BY id",
            &[&note_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| row.get(0))
        .collect()
}

#[tokio::test]
async fn creates_note_with_the_users_uploads() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let mine = insert_upload(&db, account.user_id, "mine.jpg").await;
    let bob = create_user(&db, "bob@example.com").await;
    let theirs = insert_upload(&db, bob, "theirs.jpg").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/notes/"),
            json!({"text": "Yum", "attachment_upload_ids": [mine.to_string(), theirs.to_string()]}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    let note_id: i32 = body["id"].as_str().unwrap().parse().unwrap();
    assert_eq!(body["text"], "Yum");
    assert_eq!(body["type"], "note");
    assert_eq!(body["created_by"]["id"], account.user_id);
    assert_eq!(body["reactions"], json!([]));
    assert_eq!(body["attachments"].as_array().unwrap().len(), 1);
    assert_eq!(body["attachments"][0]["id"], mine.to_string());
    assert_eq!(
        body["attachments"][0]["url"],
        "https://images.test/mine.jpg"
    );
    assert_eq!(body["attachments"][0]["isPrimary"], false);
    assert_eq!(note_upload_ids(&db, note_id).await, [mine]);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn marks_the_recipes_primary_image() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let upload_id = set_primary_image(&db, recipe_id, "a.jpg").await;
    execute(
        &db,
        "UPDATE core_upload SET created_by_id = $2 WHERE id = $1",
        &[&upload_id, &account.user_id],
    )
    .await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/notes/"),
            json!({"text": "", "attachment_upload_ids": [upload_id.to_string()]}),
        )
        .await;

    assert_eq!(response.json()["attachments"][0]["isPrimary"], true);
}

#[tokio::test]
async fn creating_on_other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/notes/"),
            json!({"text": "Hi", "attachment_upload_ids": []}),
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(count(&db, "SELECT count(*) FROM core_note", &[]).await, 0);
}

#[tokio::test]
async fn invalid_upload_ids_are_rejected() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/notes/"),
            json!({"text": "Hi", "attachment_upload_ids": ["abc"]}),
        )
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(count(&db, "SELECT count(*) FROM core_note", &[]).await, 0);
}

#[tokio::test]
async fn updates_note_and_versions_its_previous_state() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    let old = insert_upload(&db, account.user_id, "old.jpg").await;
    let new = insert_upload(&db, account.user_id, "new.jpg").await;
    execute(
        &db,
        "UPDATE core_upload SET note_id = $2 WHERE id = $1",
        &[&old, &note_id],
    )
    .await;

    let response = app
        .patch(
            &format!("/api/v1/notes/{note_id}/"),
            json!({"text": "Very yum", "attachment_upload_ids": [new.to_string()]}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["text"], "Very yum");
    assert_eq!(body["attachments"][0]["id"], new.to_string());
    assert_eq!(note_upload_ids(&db, note_id).await, [new]);
    let version = query_one(
        &db,
        "SELECT text, upload_ids, actor_id FROM note_historical WHERE note_id = $1",
        &[&note_id],
    )
    .await;
    assert_eq!(version.get::<_, String>(0), "Yum");
    assert_eq!(version.get::<_, Vec<i32>>(1), [old]);
    assert_eq!(version.get::<_, Option<i32>>(2), Some(account.user_id));
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn empty_values_leave_the_note_as_is() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    let upload = insert_upload(&db, account.user_id, "a.jpg").await;
    execute(
        &db,
        "UPDATE core_upload SET note_id = $2 WHERE id = $1",
        &[&upload, &note_id],
    )
    .await;

    let response = app
        .patch(
            &format!("/api/v1/notes/{note_id}/"),
            json!({"text": "", "attachment_upload_ids": []}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["text"], "Yum");
    assert_eq!(note_upload_ids(&db, note_id).await, [upload]);
}

#[tokio::test]
async fn only_the_author_can_update() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;
    add_member(&db, account.team_id, bob).await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, bob, "Bob's").await;

    let response = app
        .patch(
            &format!("/api/v1/notes/{note_id}/"),
            json!({"text": "Mine"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "missing_perms");
    assert_eq!(
        count(&db, "SELECT count(*) FROM note_historical", &[]).await,
        0
    );
}

#[tokio::test]
async fn other_teams_notes_are_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;
    let note_id = insert_note(&db, recipe_id, other.user_id, "Bob's").await;

    let response = app
        .patch(
            &format!("/api/v1/notes/{note_id}/"),
            json!({"text": "Mine"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn deletes_note_with_its_reactions_and_versions() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    insert_reaction(&db, note_id, account.user_id, "😆").await;
    let upload = insert_upload(&db, account.user_id, "a.jpg").await;
    execute(
        &db,
        "UPDATE core_upload SET note_id = $2 WHERE id = $1",
        &[&upload, &note_id],
    )
    .await;
    {
        let client = db.get().await.unwrap();
        save_note_version(&**client, note_id, account.user_id)
            .await
            .unwrap();
    }

    let response = app.delete(&format!("/api/v1/notes/{note_id}/")).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let row = query_one(
        &db,
        "SELECT
            (SELECT count(*) FROM core_note),
            (SELECT count(*) FROM core_reaction),
            (SELECT count(*) FROM note_historical),
            (SELECT count(*) FROM core_upload WHERE note_id IS NULL)",
        &[],
    )
    .await;
    assert_eq!(
        (
            row.get::<_, i64>(0),
            row.get::<_, i64>(1),
            row.get::<_, i64>(2),
            row.get::<_, i64>(3)
        ),
        (0, 0, 0, 1)
    );
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn deleting_someone_elses_or_a_missing_note_is_a_no_op() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;
    add_member(&db, account.team_id, bob).await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, bob, "Bob's").await;

    let theirs = app.delete(&format!("/api/v1/notes/{note_id}/")).await;
    let missing = app.delete("/api/v1/notes/999/").await;

    assert_eq!(theirs.status, StatusCode::NO_CONTENT);
    assert_eq!(missing.status, StatusCode::NO_CONTENT);
    assert_eq!(count(&db, "SELECT count(*) FROM core_note", &[]).await, 1);
    assert!(app.ably.published().is_empty());
}
