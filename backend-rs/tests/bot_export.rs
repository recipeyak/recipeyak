//! GET /api/v1/bot-recipes/{id}, /recipes.{json,yaml,yml} and
//! /recipes/{id}.{json,yaml,yml}

mod common;

use axum::http::{StatusCode, header};
use common::{Setup, TestApp, create_account, create_recipe, execute, set_primary_image, setup};

#[tokio::test]
async fn bot_page_previews_any_recipe() {
    let Setup { db, account, .. } = setup().await;
    let recipe = create_recipe(&db, account.team_id, "Mac & \"Cheese\" <b>").await;
    execute(
        &db,
        "UPDATE core_recipe SET author = 'O''Neil' WHERE id = $1",
        &[&recipe],
    )
    .await;
    set_primary_image(&db, recipe, "1/a/IMG 1.jpg").await;
    let plain = create_recipe(&db, account.team_id, "Toast").await;
    // no session needed
    let app = TestApp::new(&db);

    let response = app
        .get(&format!("/api/v1/bot-recipes/{recipe}-mac-cheese"))
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        response.headers[header::CONTENT_TYPE],
        "text/html; charset=utf-8"
    );
    assert_eq!(
        String::from_utf8(response.body).unwrap(),
        format!(
            "<html>\n<head>\n<meta property=\"og:title\" content=\"Mac &amp; &quot;Cheese&quot; &lt;b&gt; by O&#x27;Neil\" />\n\n\
             <meta property=\"og:image\" content=\"https://images.test/1/a/IMG%201.jpg?twic=v1/cover=1200x910/quality=30\" />\n\n\
             <link rel=\"apple-touch-icon\" href=\"https://images-cdn.recipeyak.com/recipeyak-logo-3x-white.png\">\n\
             <meta http-equiv=\"refresh\" content=\"0; url=https://recipeyak.com/recipes/{recipe}/\">\n</head>\n</html>"
        )
    );
    let body =
        String::from_utf8(app.get(&format!("/api/v1/bot-recipes/{plain}")).await.body).unwrap();
    assert!(body.contains("content=\"Toast\" />\n\n<link"), "{body}");

    for uri in ["/api/v1/bot-recipes/999999", "/api/v1/bot-recipes/1x"] {
        assert_eq!(app.get(uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn exports_the_teams_recipes() {
    let Setup { db, account, app } = setup().await;
    let recipe = create_recipe(&db, account.team_id, "Crème brûlée").await;
    execute(
        &db,
        "UPDATE core_recipe SET author = '', tags = '{dessert}' WHERE id = $1",
        &[&recipe],
    )
    .await;
    // positions sort by code point: "B" < "a"
    execute(
        &db,
        "INSERT INTO core_ingredient (recipe_id, quantity, name, description, position, optional, created, modified)
         VALUES ($1, '2', 'eggs', '', 'a', true, now(), now()), ($1, '1 cup', 'cream', 'cold', 'c', false, now(), now())",
        &[&recipe],
    )
    .await;
    execute(
        &db,
        "INSERT INTO core_section (recipe_id, title, position, created, modified) VALUES ($1, 'Custard', 'B', now(), now())",
        &[&recipe],
    )
    .await;
    execute(
        &db,
        "INSERT INTO core_step (recipe_id, text, position, created, modified) VALUES ($1, 'Bake.', 'b', now(), now()), ($1, 'Mix.', 'a', now(), now())",
        &[&recipe],
    )
    .await;
    let other = create_account(&db, "bob@example.com").await;
    let secret = create_recipe(&db, other.team_id, "Secret").await;

    let response = app.get(&format!("/recipes/{recipe}.json")).await;

    assert_eq!(response.headers[header::CONTENT_TYPE], "application/json");
    // indent=2 and ensure_ascii, like Django's; empty, false and null dropped
    assert_eq!(
        String::from_utf8(response.body).unwrap(),
        format!(
            "{{\n  \"id\": {recipe},\n  \"name\": \"Cr\\u00e8me br\\u00fbl\\u00e9e\",\n  \"ingredients\": [\n    {{\n      \"section\": \"Custard\"\n    }},\n    {{\n      \"quantity\": \"2\",\n      \"name\": \"eggs\",\n      \"optional\": true\n    }},\n    {{\n      \"quantity\": \"1 cup\",\n      \"name\": \"cream\",\n      \"description\": \"cold\"\n    }}\n  ],\n  \"steps\": [\n    \"Mix.\",\n    \"Bake.\"\n  ],\n  \"tags\": [\n    \"dessert\"\n  ]\n}}"
        )
    );

    let all: serde_json::Value = app.get("/recipes.json").await.json();
    assert_eq!(all.as_array().unwrap().len(), 1);
    let yaml = app.get("/recipes.yml").await;
    assert_eq!(yaml.headers[header::CONTENT_TYPE], "text/x-yaml");
    let yaml: serde_json::Value = serde_norway::from_slice(&yaml.body).unwrap();
    assert_eq!(yaml, all);

    let other_team = app.get(&format!("/recipes/{secret}.json")).await;
    assert_eq!(other_team.status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn export_signed_out_redirects_to_login() {
    let Setup { db, .. } = setup().await;
    let app = TestApp::new(&db);

    let response = app.get("/recipes/1.json?a=1&b=2").await;

    assert_eq!(response.status, StatusCode::FOUND);
    assert_eq!(
        response.headers[header::LOCATION],
        "/login/?next=/recipes/1.json%3Fa%3D1%26b%3D2"
    );
}
