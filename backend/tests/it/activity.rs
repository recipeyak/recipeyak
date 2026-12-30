use crate::common::{
    Setup, TestDb, create_account, create_recipe, execute, insert, set_primary_image, setup,
};
use serde_json::{Value, json};

async fn event(db: &TestDb, recipe_id: i32, user_id: i32, action: &str, minutes_ago: i32) -> i32 {
    insert(
        db,
        "INSERT INTO timeline_event (recipe_id, action, created_by_id, created, modified)
         VALUES ($1, $2, $3, now() - make_interval(mins => $4), now()) RETURNING id",
        &[&recipe_id, &action, &user_id, &minutes_ago],
    )
    .await
}

async fn note(db: &TestDb, recipe_id: i32, user_id: i32, text: &str, minutes_ago: i32) -> i32 {
    insert(
        db,
        "INSERT INTO core_note (text, created_by_id, recipe_id, created, modified)
         VALUES ($1, $2, $3, now() - make_interval(mins => $4), now()) RETURNING id",
        &[&text, &user_id, &recipe_id, &minutes_ago],
    )
    .await
}

fn ids(body: &Value) -> Vec<&str> {
    body.as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn lists_the_teams_comments_and_recipe_events_newest_first() {
    let Setup { db, account, app } = setup().await;
    let recipe = create_recipe(&db, account.team_id, "Soup").await;
    execute(
        &db,
        "UPDATE core_recipe SET author = 'Melissa Clark' WHERE id = $1",
        &[&recipe],
    )
    .await;
    let image_id = set_primary_image(&db, recipe, "1/a/soup.jpg").await;
    let created = event(&db, recipe, account.user_id, "created", 30).await;
    event(&db, recipe, account.user_id, "set_primary_image", 25).await;
    let comment = note(&db, recipe, account.user_id, "Too salty", 20).await;
    let upload = insert(
        &db,
        "INSERT INTO core_upload (bucket, key, content_type, completed, note_id, created_by_id, created, modified)
         VALUES ('b', '1/b/photo.jpg', 'image/jpeg', true, $1, $2, now(), now()) RETURNING id",
        &[&comment, &account.user_id],
    )
    .await;
    let archived = event(&db, recipe, account.user_id, "archived", 10).await;

    let other = create_account(&db, "bob@example.com").await;
    let secret = create_recipe(&db, other.team_id, "Secret").await;
    event(&db, secret, other.user_id, "created", 0).await;
    note(&db, secret, other.user_id, "secret", 0).await;

    let body = app.get("/api/v1/activity/").await.json();

    assert_eq!(
        ids(&body),
        [
            format!("event-{archived}"),
            format!("note-{comment}"),
            format!("event-{created}"),
        ]
    );
    assert_eq!(body[0]["action"], "archived");
    assert_eq!(body[0]["note"], json!(null));
    assert_eq!(body[1]["action"], "commented");
    assert_eq!(
        body[1]["note"],
        json!({
            "id": comment,
            "text": "Too salty",
            "attachments": [{
                "id": upload,
                "url": "https://images.test/1/b/photo.jpg",
                "backgroundUrl": null,
                "contentType": "image/jpeg",
            }],
        })
    );
    assert_eq!(body[1]["createdBy"]["id"], account.user_id);
    assert_eq!(
        body[1]["recipe"],
        json!({
            "id": recipe,
            "name": "Soup",
            "author": "Melissa Clark",
            "archivedAt": null,
            "primaryImage": {
                "id": image_id,
                "url": "https://images.test/1/a/soup.jpg",
                "backgroundUrl": null,
            },
        })
    );
    assert_eq!(body[2]["action"], "created");
}

#[tokio::test]
async fn an_undone_archive_is_hidden() {
    let Setup { db, account, app } = setup().await;
    let recipe = create_recipe(&db, account.team_id, "Soup").await;
    event(&db, recipe, account.user_id, "archived", 30).await;
    event(&db, recipe, account.user_id, "unarchived", 20).await;
    let archived_again = event(&db, recipe, account.user_id, "archived", 10).await;

    let body = app.get("/api/v1/activity/").await.json();

    assert_eq!(ids(&body), [format!("event-{archived_again}")]);
}

#[tokio::test]
async fn activity_older_than_14_days_is_hidden() {
    const DAY: i32 = 24 * 60;
    let Setup { db, account, app } = setup().await;
    let recipe = create_recipe(&db, account.team_id, "Soup").await;
    event(&db, recipe, account.user_id, "created", 15 * DAY).await;
    note(&db, recipe, account.user_id, "Too salty", 15 * DAY).await;
    let recent = note(&db, recipe, account.user_id, "Better", 13 * DAY).await;

    let body = app.get("/api/v1/activity/").await.json();

    assert_eq!(ids(&body), [format!("note-{recent}")]);
}
