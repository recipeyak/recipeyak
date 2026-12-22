//! DELETE /api/v1/recipes/{recipe_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, assert_recipe_published, count, create_account, create_recipe, date, execute,
    insert_ingredient, insert_note, insert_reaction, insert_section, insert_step, insert_upload,
    query_one, schedule_recipe, setup,
};
use recipeyak::versioning::{save_note_version, save_recipe_version};

#[tokio::test]
async fn deletes_recipe_and_what_cascades_from_it() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let other_recipe_id = create_recipe(&db, account.team_id, "Waffles").await;
    let ingredient_id = insert_ingredient(&db, recipe_id, "1 cup", "flour", "a").await;
    insert_step(&db, recipe_id, "Mix.", "a").await;
    insert_section(&db, recipe_id, "Batter", "b").await;
    let note_id = insert_note(&db, recipe_id, account.user_id, "Yum").await;
    insert_reaction(&db, note_id, account.user_id, "❤️").await;
    let note_upload_id = insert_upload(&db, account.user_id, "note.jpg").await;
    let recipe_upload_id = insert_upload(&db, account.user_id, "recipe.jpg").await;
    execute(
        &db,
        "UPDATE core_upload SET note_id = $2 WHERE id = $1",
        &[&note_upload_id, &note_id],
    )
    .await;
    execute(
        &db,
        "UPDATE core_upload SET recipe_id = $2 WHERE id = $1",
        &[&recipe_upload_id, &recipe_id],
    )
    .await;
    let scheduled_id = schedule_recipe(&db, &account, recipe_id, date("2026-10-05")).await;
    execute(
        &db,
        "INSERT INTO schedule_event (scheduled_recipe_id, actor_id, before_on, after_on, created, modified)
         VALUES ($1, $2, '2026-10-04', '2026-10-05', now(), now())",
        &[&scheduled_id, &account.user_id],
    )
    .await;
    for sql in [
        "INSERT INTO timeline_event (recipe_id, created_by_id, action, created, modified) VALUES ($1, $2, 'created', now(), now())",
        "INSERT INTO recipe_view (recipe_id, user_id, last_visited_at, count, created, modified) VALUES ($1, $2, now(), 1, now(), now())",
        "INSERT INTO recipe_favorite (recipe_id, user_id, created, modified) VALUES ($1, $2, now(), now())",
        "INSERT INTO core_recipechange (recipe_id, actor_id, before, after, change_type, created, modified) VALUES ($1, $2, '', 'x', 'NAME', now(), now())",
    ] {
        execute(&db, sql, &[&recipe_id, &account.user_id]).await;
    }
    execute(
        &db,
        "INSERT INTO recipe_cook_checklist_check (recipe_id, ingredient_id, checked, created, modified)
         VALUES ($1, $2, true, now(), now())",
        &[&recipe_id, &ingredient_id],
    )
    .await;
    {
        let client = db.get().await.unwrap();
        save_recipe_version(&**client, recipe_id, Some(account.user_id), None)
            .await
            .unwrap();
        save_note_version(&**client, note_id, account.user_id)
            .await
            .unwrap();
    }
    // Untouched, on another recipe.
    insert_step(&db, other_recipe_id, "Heat the iron.", "a").await;

    let response = app.delete(&format!("/api/v1/recipes/{recipe_id}/")).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    for table in [
        "core_recipe",
        "core_ingredient",
        "core_step",
        "core_section",
        "core_note",
        "core_reaction",
        "note_historical",
        "recipe_historical",
        "ingredient_historical",
        "section_historical",
        "step_historical",
        "core_scheduledrecipe",
        "schedule_event",
        "timeline_event",
        "recipe_view",
        "recipe_cook_checklist_check",
    ] {
        let remaining = count(&db, &format!("SELECT count(*) FROM {table}"), &[]).await;
        let expected = match table {
            "core_recipe" | "core_step" => 1,
            _ => 0,
        };
        assert_eq!(remaining, expected, "{table}");
    }
    // `SET_NULL` relations are kept and unlinked.
    let row = query_one(
        &db,
        "SELECT
            (SELECT count(*) FROM core_recipechange WHERE recipe_id IS NULL),
            (SELECT count(*) FROM recipe_favorite WHERE recipe_id IS NULL),
            (SELECT count(*) FROM core_upload WHERE recipe_id IS NULL AND note_id IS NULL)",
        &[],
    )
    .await;
    assert_eq!(
        (
            row.get::<_, i64>(0),
            row.get::<_, i64>(1),
            row.get::<_, i64>(2)
        ),
        (1, 1, 2)
    );
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;

    let response = app.delete(&format!("/api/v1/recipes/{recipe_id}/")).await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(count(&db, "SELECT count(*) FROM core_recipe", &[]).await, 1);
    assert!(app.ably.published().is_empty());
}
