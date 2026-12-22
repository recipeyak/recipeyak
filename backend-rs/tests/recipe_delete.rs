//! DELETE /api/v1/recipes/{recipe_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, assert_recipe_published, count, create_account, create_recipe, fill_recipe, insert_step,
    query_one, setup,
};

#[tokio::test]
async fn deletes_recipe_and_what_cascades_from_it() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let other_recipe_id = create_recipe(&db, account.team_id, "Waffles").await;
    fill_recipe(&db, &account, recipe_id).await;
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
