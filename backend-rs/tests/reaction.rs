//! POST /api/v1/notes/{note_id}/reactions/
//! DELETE /api/v1/reactions/{reaction_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, add_member, assert_recipe_published, count, create_account, create_recipe, create_user,
    insert_note, insert_reaction, setup,
};
use serde_json::json;

#[tokio::test]
async fn creates_reaction() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;

    let response = app
        .post(
            &format!("/api/v1/notes/{note_id}/reactions/"),
            json!({"type": "❤️"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert!(body["id"].is_string());
    assert_eq!(body["type"], "❤️");
    assert_eq!(body["note_id"], note_id);
    assert_eq!(body["user"]["id"], account.user_id);
    assert_eq!(body["user"]["email"], "alice@example.com");
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn reacting_twice_returns_the_existing_reaction() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    let uri = format!("/api/v1/notes/{note_id}/reactions/");

    let first = app.post(&uri, json!({"type": "😆"})).await.json();
    let second = app.post(&uri, json!({"type": "😆"})).await.json();
    let other = app.post(&uri, json!({"type": "🤮"})).await.json();

    assert_eq!(first["id"], second["id"]);
    assert_ne!(first["id"], other["id"]);
    assert_eq!(
        count(&db, "SELECT count(*) FROM core_reaction", &[]).await,
        2
    );
}

#[tokio::test]
async fn unknown_emoji_is_rejected() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;

    let response = app
        .post(
            &format!("/api/v1/notes/{note_id}/reactions/"),
            json!({"type": "👍"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn reacting_to_other_teams_note_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;
    let note_id = insert_note(&db, recipe_id, other.user_id, "Bob's").await;

    let response = app
        .post(
            &format!("/api/v1/notes/{note_id}/reactions/"),
            json!({"type": "❤️"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(
        count(&db, "SELECT count(*) FROM core_reaction", &[]).await,
        0
    );
}

#[tokio::test]
async fn deletes_own_reaction() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    let reaction_id = insert_reaction(&db, note_id, account.user_id, "❤️").await;

    let response = app
        .delete(&format!("/api/v1/reactions/{reaction_id}/"))
        .await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(
        count(&db, "SELECT count(*) FROM core_reaction", &[]).await,
        0
    );
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn deleting_someone_elses_or_a_missing_reaction_is_a_no_op() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;
    add_member(&db, account.team_id, bob).await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    let reaction_id = insert_reaction(&db, note_id, bob, "❤️").await;

    let theirs = app
        .delete(&format!("/api/v1/reactions/{reaction_id}/"))
        .await;
    let missing = app.delete("/api/v1/reactions/999/").await;

    assert_eq!(theirs.status, StatusCode::NO_CONTENT);
    assert_eq!(missing.status, StatusCode::NO_CONTENT);
    assert_eq!(
        count(&db, "SELECT count(*) FROM core_reaction", &[]).await,
        1
    );
    assert!(app.ably.published().is_empty());
}
