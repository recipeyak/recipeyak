//! GET /api/v1/recipes/{recipe_id}/
//!
//! The response was also diffed against Django's for the same data, so these
//! cover the behavior rather than every field.

use crate::common::{
    Account, Setup, create_account, create_calendar, create_recipe, date, execute, insert,
    schedule_recipe, set_primary_image, setup,
};
use axum::http::StatusCode;
use chrono::{Days, Utc};
use serde_json::json;

async fn add_ingredient(db: &crate::common::TestDb, recipe_id: i32, name: &str, position: &str) {
    execute(
        db,
        "INSERT INTO core_ingredient (recipe_id, quantity, name, description, position, optional, created, modified)
         VALUES ($1, '1', $2, '', $3, false, now(), now())",
        &[&recipe_id, &name, &position],
    )
    .await;
}

#[tokio::test]
async fn returns_recipe() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    add_ingredient(&db, recipe_id, "flour", "b").await;
    add_ingredient(&db, recipe_id, "eggs", "a").await;
    execute(
        &db,
        "INSERT INTO core_step (recipe_id, text, position, created, modified) VALUES ($1, 'Mix.', 'a', now(), now())",
        &[&recipe_id],
    )
    .await;

    let response = app.get(&format!("/api/v1/recipes/{recipe_id}/")).await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["id"], recipe_id);
    assert_eq!(body["name"], "Pancakes");
    let names: Vec<_> = body["ingredients"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["eggs", "flour"]);
    assert_eq!(body["steps"][0]["text"], "Mix.");
    assert_eq!(body["user_favorite"], false);
    assert_eq!(body["primaryImage"], json!(null));
    assert_eq!(body["versions"], json!([]));
}

#[tokio::test]
async fn other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;

    let response = app.get(&format!("/api/v1/recipes/{recipe_id}/")).await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn recent_schedules_are_within_three_weeks_on_pinned_calendar() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let today = Utc::now().date_naive();
    let in_window = schedule_recipe(&db, &account, recipe_id, today - Days::new(21)).await;
    schedule_recipe(&db, &account, recipe_id, today - Days::new(22)).await;
    schedule_recipe(&db, &account, recipe_id, today + Days::new(22)).await;

    let response = app.get(&format!("/api/v1/recipes/{recipe_id}/")).await;

    let schedules = &response.json()["recentSchedules"];
    assert_eq!(
        schedules,
        &json!([{"id": in_window, "on": today - Days::new(21)}])
    );
}

#[tokio::test]
async fn timeline_has_notes_then_events_without_primary_image_changes() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert(
        &db,
        "INSERT INTO core_note (recipe_id, text, created_by_id, created, modified)
         VALUES ($1, 'So good', $2, now(), now()) RETURNING id",
        &[&recipe_id, &account.user_id],
    )
    .await;
    execute(
        &db,
        "INSERT INTO core_reaction (note_id, emoji, created_by_id, created, modified) VALUES ($1, '❤️', $2, now(), now())",
        &[&note_id, &account.user_id],
    )
    .await;
    for action in ["created", "set_primary_image"] {
        execute(
            &db,
            "INSERT INTO timeline_event (recipe_id, action, created, modified) VALUES ($1, $2, now(), now())",
            &[&recipe_id, &action],
        )
        .await;
    }

    let response = app.get(&format!("/api/v1/recipes/{recipe_id}/")).await;

    let items = response.json()["timelineItems"].clone();
    assert_eq!(items.as_array().unwrap().len(), 2);
    assert_eq!(items[0]["type"], "note");
    assert_eq!(items[0]["id"], note_id.to_string());
    assert_eq!(items[0]["created_by"]["name"], "alice@example.com");
    assert_eq!(items[0]["reactions"][0]["type"], "❤️");
    assert_eq!(items[1]["type"], "recipe");
    assert_eq!(items[1]["action"], "created");
    assert_eq!(items[1]["created_by"], json!(null));
}

#[tokio::test]
async fn includes_versions_newest_first() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    for (name, age) in [("Old", "2 days"), ("New", "1 day")] {
        let version_id = insert(
            &db,
            "INSERT INTO recipe_historical (recipe_id, team_id, actor_id, name, created, modified)
             VALUES ($1, $2, $3, $4, now() - $5::text::interval, now()) RETURNING id",
            &[&recipe_id, &account.team_id, &account.user_id, &name, &age],
        )
        .await;
        execute(
            &db,
            "INSERT INTO step_historical (recipe_historical_id, team_id, step_id, text, position, created, modified)
             VALUES ($1, $2, 42, 'Mix.', 'a', now(), now())",
            &[&version_id, &account.team_id],
        )
        .await;
    }
    let image_id = set_primary_image(&db, recipe_id, "1/ab/100% rye #2.jpg").await;
    execute(
        &db,
        "UPDATE recipe_historical SET primary_image_id = $1",
        &[&image_id],
    )
    .await;

    let response = app.get(&format!("/api/v1/recipes/{recipe_id}/")).await;

    let versions = response.json()["versions"].clone();
    // Escaped like `primaryImage.url`, where Django's `_get_versions`
    // appends the key as-is.
    assert_eq!(
        versions[0]["primary_image"],
        json!({"id": image_id, "url": "https://images.test/1/ab/100%25%20rye%20%232.jpg", "backgroundUrl": null})
    );
    assert_eq!(
        versions[0]["actor"]["avatar_url"],
        "/avatar/c160f8cc69a4f0bf2b0362752353d060?d=identicon&r=g"
    );
    assert_eq!(versions[0]["name"], "New");
    assert_eq!(versions[1]["name"], "Old");
    assert_eq!(versions[0]["actor"]["name"], "alice@example.com");
    assert_eq!(
        versions[0]["steps"],
        json!([{"id": 42, "text": "Mix.", "position": "a"}])
    );
}

#[tokio::test]
async fn schedules_are_every_calendar_in_the_team_newest_first() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let lunches = Account {
        calendar_id: create_calendar(&db, account.team_id, "Lunches").await,
        ..account
    };
    let first = schedule_recipe(&db, &account, recipe_id, date("1776-01-01")).await;
    let third = schedule_recipe(&db, &lunches, recipe_id, date("1776-03-01")).await;
    let second = schedule_recipe(&db, &account, recipe_id, date("1776-02-01")).await;
    // another team's, which shouldn't happen, but isn't the recipe's
    let other = create_account(&db, "bob@example.com").await;
    schedule_recipe(&db, &other, recipe_id, date("1776-04-01")).await;

    let response = app.get(&format!("/api/v1/recipes/{recipe_id}/")).await;

    assert_eq!(
        response.json()["schedules"],
        json!([
            {"id": third, "on": "1776-03-01"},
            {"id": second, "on": "1776-02-01"},
            {"id": first, "on": "1776-01-01"},
        ])
    );
}
