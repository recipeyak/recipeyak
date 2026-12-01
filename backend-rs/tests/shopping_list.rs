//! GET /api/v1/shoppinglist/
//!
//! The combining itself is checked against Django in `ingredients.rs`.

mod common;

use axum::http::StatusCode;
use chrono::NaiveDate;
use common::{
    Account, Setup, TestDb, create_calendar, create_recipe, execute, query_one, schedule_recipe,
    setup,
};
use recipeyak::ingredients::category::category;
use serde_json::json;

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

async fn add_ingredients(db: &TestDb, recipe_id: i32, ingredients: &[(&str, &str)]) {
    for (i, (quantity, name)) in ingredients.iter().enumerate() {
        execute(
            db,
            "INSERT INTO core_ingredient (recipe_id, quantity, name, description, position, optional, created, modified)
             VALUES ($1, $2, $3, '', $4, false, now(), now())",
            &[&recipe_id, quantity, name, &format!("{i:03}")],
        )
        .await;
    }
}

const URI: &str = "/api/v1/shoppinglist/?start=2030-01-01&end=2030-01-31";

#[tokio::test]
async fn combines_scheduled_recipes_on_the_pinned_calendar() {
    let Setup { db, account, app } = setup().await;
    let pancakes = create_recipe(&db, account.team_id, "Pancakes").await;
    add_ingredients(&db, pancakes, &[("1 cup", "flour"), ("2", "eggs")]).await;
    let cake = create_recipe(&db, account.team_id, "Cake").await;
    add_ingredients(
        &db,
        cake,
        &[
            ("2 tablespoons", "flour"),
            ("1", "egg"),
            ("1 bag", "chocolate chips"),
        ],
    )
    .await;
    let pancakes_scheduled = schedule_recipe(&db, &account, pancakes, date("2030-01-03")).await;
    let first_cake = schedule_recipe(&db, &account, cake, date("2030-01-02")).await;
    schedule_recipe(&db, &account, cake, date("2030-01-05")).await;
    // out of range, and on another calendar
    schedule_recipe(&db, &account, pancakes, date("2030-02-01")).await;
    let lunches = Account {
        calendar_id: create_calendar(&db, account.team_id, "Lunches").await,
        ..account
    };
    schedule_recipe(&db, &lunches, pancakes, date("2030-01-10")).await;

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    // Newest first: cake (5th), pancakes (3rd), cake again (2nd), so names
    // are in the order cake lists them, and cake's ingredients count twice.
    let quantity = |quantity: &str, unit: &str, unknown: Option<&str>| json!([{"quantity": quantity, "unit": unit, "unknown_unit": unknown}]);
    let expected = [
        // totals are in the smaller unit, like Django: 2 tbsp + 1 cup + 2 tbsp
        ("flour", quantity("20", "TABLESPOON", None)),
        ("eggs", quantity("4", "NONE", None)),
        ("chocolate chips", quantity("2", "UNKNOWN", Some("bag"))),
    ];
    let ingredients = body["ingredients"].as_object().unwrap();
    // from the raw body, since serde_json's maps sort their keys
    #[derive(serde::Deserialize)]
    struct Ordered {
        ingredients: indexmap::IndexMap<String, serde_json::Value>,
    }
    let ordered: Ordered = serde_json::from_slice(&response.body).unwrap();
    let names: Vec<_> = ordered.ingredients.keys().cloned().collect();
    assert_eq!(names, ["flour", "eggs", "chocolate chips"]);
    for (name, quantities) in expected {
        assert_eq!(ingredients[name]["quantities"], quantities, "{name}");
        assert_eq!(ingredients[name]["category"], category(name), "{name}");
    }
    // cake keeps its first place, with the later schedule's id
    assert_eq!(
        body["recipes"],
        json!([
            {"scheduledRecipeId": first_cake, "recipeId": cake, "recipeName": "Cake"},
            {"scheduledRecipeId": pancakes_scheduled, "recipeId": pancakes, "recipeName": "Pancakes"},
        ])
    );

    // saved as Django saves it: a JSON string of the ingredients
    let saved: String = query_one(
        &db,
        "SELECT ingredients #>> '{}' FROM core_shoppinglist WHERE jsonb_typeof(ingredients) = 'string'",
        &[],
    )
    .await
    .get(0);
    let saved: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(saved, body["ingredients"]);
}

#[tokio::test]
async fn incompatible_units_are_an_error_like_django() {
    let Setup { db, account, app } = setup().await;
    let recipe = create_recipe(&db, account.team_id, "Odd").await;
    add_ingredients(&db, recipe, &[("1 cup + 2 oz", "flour")]).await;
    schedule_recipe(&db, &account, recipe, date("2030-01-01")).await;

    let response = app.get(URI).await;

    assert_eq!(response.status, StatusCode::INTERNAL_SERVER_ERROR);
}
