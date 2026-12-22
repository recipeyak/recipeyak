//! POST /api/v1/recipes/{recipe_id}/ingredients/
//! PATCH /api/v1/ingredients/{ingredient_id}/
//! DELETE /api/v1/ingredients/{ingredient_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, assert_recipe_published, count, create_account, create_recipe, execute,
    insert_ingredient, query_one, recipe_changes, recipe_version_count, setup,
};
use serde_json::json;

#[tokio::test]
async fn creates_ingredient() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/ingredients/"),
            json!({
                "quantity": " 1 tablespoon ",
                "name": "black pepper",
                "description": "roughly ground",
                "position": "a",
            }),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["quantity"], "1 tablespoon");
    assert_eq!(body["optional"], false);
    assert_eq!(body["position"], "a");
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [(
            "INGREDIENT_CREATE".into(),
            String::new(),
            "1 tablespoon black pepper, roughly ground".into()
        )]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn creating_on_other_teams_recipe_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;

    let response = app
        .post(
            &format!("/api/v1/recipes/{recipe_id}/ingredients/"),
            json!({"quantity": "1", "name": "egg", "description": "", "position": "a"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::NOT_FOUND);
    assert_eq!(
        count(&db, "SELECT count(*) FROM core_ingredient", &[]).await,
        0
    );
}

#[tokio::test]
async fn updates_given_fields() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let ingredient_id = insert_ingredient(&db, recipe_id, "1 cup", "flour", "a").await;
    execute(
        &db,
        "UPDATE core_ingredient SET description = 'sifted' WHERE id = $1",
        &[&ingredient_id],
    )
    .await;

    let response = app
        .patch(
            &format!("/api/v1/ingredients/{ingredient_id}/"),
            json!({"quantity": " 3 cups ", "optional": true, "name": null}),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        response.json(),
        json!({
            "id": ingredient_id,
            "quantity": "3 cups",
            "name": "flour",
            "description": "sifted",
            "position": "a",
            "optional": true,
        })
    );
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [(
            "INGREDIENT_UPDATE".into(),
            "1 cup flour, sifted".into(),
            "3 cups flour, sifted [optional]".into()
        )]
    );
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn deletes_ingredient_and_its_checklist_check() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let ingredient_id = insert_ingredient(&db, recipe_id, "1 cup", "flour", "a").await;
    execute(
        &db,
        "INSERT INTO recipe_cook_checklist_check (recipe_id, ingredient_id, checked, created, modified)
         VALUES ($1, $2, true, now(), now())",
        &[&recipe_id, &ingredient_id],
    )
    .await;

    let response = app
        .delete(&format!("/api/v1/ingredients/{ingredient_id}/"))
        .await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let row = query_one(
        &db,
        "SELECT (SELECT count(*) FROM core_ingredient), (SELECT count(*) FROM recipe_cook_checklist_check)",
        &[],
    )
    .await;
    assert_eq!((row.get::<_, i64>(0), row.get::<_, i64>(1)), (0, 0));
    assert_eq!(
        recipe_changes(&db, recipe_id).await,
        [(
            "INGREDIENT_DELETE".into(),
            "1 cup flour".into(),
            String::new()
        )]
    );
    // The version has the recipe without the ingredient.
    let ingredients = count(&db, "SELECT count(*) FROM ingredient_historical", &[]).await;
    assert_eq!(ingredients, 0);
    assert_eq!(recipe_version_count(&db, recipe_id).await, 1);
    assert_recipe_published(&app, account.team_id, recipe_id);
}

#[tokio::test]
async fn other_teams_ingredient_is_not_found() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;
    let recipe_id = create_recipe(&db, other.team_id, "Secret").await;
    let ingredient_id = insert_ingredient(&db, recipe_id, "1 cup", "flour", "a").await;
    let uri = format!("/api/v1/ingredients/{ingredient_id}/");

    let update = app.patch(&uri, json!({"name": "sugar"})).await;
    let delete = app.delete(&uri).await;

    assert_eq!(update.status, StatusCode::NOT_FOUND);
    assert_eq!(delete.status, StatusCode::NOT_FOUND);
    assert_eq!(
        count(
            &db,
            "SELECT count(*) FROM core_ingredient WHERE name = 'flour'",
            &[]
        )
        .await,
        1
    );
}
