//! PATCH /api/v1/recipes/{recipe_id}/

use crate::common::{
    Setup, assert_recipe_published, count, create_account, create_recipe, execute, insert,
    query_one, recipe_changes, recipe_version_count, set_primary_image, setup,
};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde_json::json;

async fn timeline_actions(
    db: &crate::common::TestDb,
    recipe_id: i32,
) -> Vec<(String, Option<i32>)> {
    let client = db.get().await.unwrap();
    client
        .query(
            "SELECT action, upload_id FROM timeline_event WHERE recipe_id = $1 ORDER BY id",
            &[&recipe_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1)))
        .collect()
}

#[tokio::test]
async fn updates_fields_and_records_changes() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .patch(
            &format!("/api/v1/recipes/{recipe_id}/"),
            json!({
                "name": "  Crepes ",
                "author": "Julia",
                "tags": [" breakfast ", "french"],
                "servings": "4",
            }),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["id"], recipe_id);
    assert_eq!(body["name"], "Crepes");
    assert_eq!(body["author"], "Julia");
    assert_eq!(body["tags"], json!(["breakfast", "french"]));
    assert_eq!(body["servings"], "4");
    assert_eq!(body["time"], json!(null));
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [
            ("NAME".into(), "Pancakes".into(), "Crepes".into()),
            ("AUTHOR".into(), String::new(), "Julia".into()),
            ("SERVINGS".into(), String::new(), "4".into()),
        ]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_eq!(body["versions"].as_array().unwrap().len(), 1);
    assert_eq!(body["versions"][0]["name"], "Crepes");
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn unchanged_fields_are_not_recorded() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .patch(
            &format!("/api/v1/recipes/{recipe_id}/"),
            json!({"name": "Pancakes"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert!(recipe_changes(&db, recipe_id).await.is_empty());
}

#[tokio::test]
async fn null_clears_and_missing_leaves_fields() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    execute(
        &db,
        "UPDATE core_recipe SET author = 'Julia', source = 'Book' WHERE id = $1",
        &[&recipe_id],
    )
    .await;

    let response = app
        .patch(
            &format!("/api/v1/recipes/{recipe_id}/"),
            json!({"author": null}),
        )
        .await;

    let body = response.json();
    assert_eq!(body["author"], json!(null));
    assert_eq!(body["source"], "Book");
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [("AUTHOR".into(), "Julia".into(), String::new())]
    );
}

#[tokio::test]
async fn null_name_is_rejected() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .patch(
            &format!("/api/v1/recipes/{recipe_id}/"),
            json!({"name": null}),
        )
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(recipe_version_count(&db, recipe_id).await, 0);
}

#[tokio::test]
async fn archiving_and_unarchiving_add_timeline_events() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let uri = format!("/api/v1/recipes/{recipe_id}/");

    let response = app
        .patch(&uri, json!({"archived_at": "2026-10-05T12:00:00Z"}))
        .await;
    assert_eq!(response.json()["archived_at"], "2026-10-05T12:00:00Z");
    let archived_at: Option<DateTime<Utc>> = query_one(
        &db,
        "SELECT archived_at FROM core_recipe WHERE id = $1",
        &[&recipe_id],
    )
    .await
    .get(0);
    assert!(archived_at.is_some());

    // Archiving again at the same time isn't a change.
    app.patch(&uri, json!({"archived_at": "2026-10-05T12:00:00Z"}))
        .await;
    app.patch(&uri, json!({"archived_at": null})).await;

    assert_eq!(
        timeline_actions(&db, recipe_id).await,
        [("archived".into(), None), ("unarchived".into(), None)]
    );
}

#[tokio::test]
async fn favorites_and_unfavorites() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let uri = format!("/api/v1/recipes/{recipe_id}/");

    let response = app.patch(&uri, json!({"user_favorite": true})).await;
    assert_eq!(response.json()["user_favorite"], true);
    // Favoriting twice is fine.
    let response = app.patch(&uri, json!({"user_favorite": true})).await;
    assert_eq!(response.status, StatusCode::OK);
    let favorites = "SELECT count(*) FROM recipe_favorite WHERE recipe_id = $1";
    assert_eq!(count(&db, favorites, &[&recipe_id]).await, 1);

    let response = app.patch(&uri, json!({"user_favorite": false})).await;
    assert_eq!(response.json()["user_favorite"], false);
    assert_eq!(count(&db, favorites, &[&recipe_id]).await, 0);
}

#[tokio::test]
async fn sets_and_removes_primary_image() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let upload_id = insert(
        &db,
        "INSERT INTO core_upload (bucket, key, content_type, completed, recipe_id, created_by_id, created, modified)
         VALUES ('test-bucket', 'a.jpg', 'image/jpeg', true, $1, $2, now(), now()) RETURNING id",
        &[&recipe_id, &account.user_id],
    )
    .await;
    let uri = format!("/api/v1/recipes/{recipe_id}/");

    let response = app
        .patch(&uri, json!({"primaryImageId": upload_id.to_string()}))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["primaryImage"]["id"], upload_id.to_string());

    // The same image again isn't a change.
    app.patch(&uri, json!({"primaryImageId": upload_id.to_string()}))
        .await;
    let response = app.patch(&uri, json!({"primaryImageId": null})).await;
    assert_eq!(response.json()["primaryImage"], json!(null));

    assert_eq!(
        timeline_actions(&db, recipe_id).await,
        [
            ("set_primary_image".into(), Some(upload_id)),
            ("remove_primary_image".into(), None),
        ]
    );
}

#[tokio::test]
async fn unknown_primary_image_is_rejected_and_nothing_changes() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let other_recipe_id = create_recipe(&db, account.team_id, "Waffles").await;
    let other_upload_id = set_primary_image(&db, other_recipe_id, "b.jpg").await;

    for id in [other_upload_id.to_string(), "nope".to_string()] {
        let response = app
            .patch(
                &format!("/api/v1/recipes/{recipe_id}/"),
                json!({"name": "Crepes", "primaryImageId": id}),
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
        assert_eq!(response.json()["error"]["code"], "unknown_upload");
    }
    let name: String = query_one(
        &db,
        "SELECT name FROM core_recipe WHERE id = $1",
        &[&recipe_id],
    )
    .await
    .get(0);
    assert_eq!(name, "Pancakes");
    assert!(recipe_changes(&db, recipe_id).await.is_empty());
    assert!(app.ably.published().is_empty());
}

#[tokio::test]
async fn other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;

    let response = app
        .patch(
            &format!("/api/v1/recipes/{recipe_id}/"),
            json!({"name": "Mine"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(recipe_version_count(&db, recipe_id).await, 0);
}

#[tokio::test]
async fn unknown_fields_are_rejected() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .patch(
            &format!("/api/v1/recipes/{recipe_id}/"),
            json!({"nmae": "typo"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "validation_error");
}
