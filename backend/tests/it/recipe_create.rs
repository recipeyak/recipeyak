//! POST /api/v1/recipes/

use std::sync::{Arc, Mutex};

use crate::common::{
    Account, TestApp, TestDb, count, create_account, create_recipe, create_team, execute, login,
    query_one,
};
use axum::Router;
use axum::body::Bytes;
use axum::extract::{OriginalUri, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use serde_json::{Value, json};

type Uploads = Arc<Mutex<Vec<(String, Bytes)>>>;

const URL: &str = "/api/v1/recipes/";

const PIE: &str = r#"<link rel="canonical" href="/pie">
<meta property="og:image" content="/small.jpg">
<script type="application/ld+json">{
    "@context": "https://schema.org",
    "@type": "Recipe",
    "name": "Apple Pie Recipe",
    "author": {"@type": "Person", "name": "Ann"},
    "recipeYield": "8",
    "totalTime": "PT1H30M",
    "image": ["/missing.jpg", "/large.jpg"],
    "recipeIngredient": ["2 cups flour, sifted", "6 apples"],
    "recipeInstructions": [
        {"@type": "HowToStep", "text": "Mix."},
        {"@type": "HowToStep", "text": "Bake."}
    ]
}</script>
<div class="wprm-recipe-ingredient-group">
    <h4 class="wprm-recipe-group-name">Crust</h4>
    <li class="wprm-recipe-ingredient">2 cups flour, sifted</li>
</div>
<div class="wprm-recipe-ingredient-group">
    <h4 class="wprm-recipe-group-name">Filling</h4>
    <li class="wprm-recipe-ingredient">6 apples</li>
</div>"#;

/// A recipe site that's also the S3 its images are uploaded to.
struct FakeSite {
    url: String,
    uploads: Uploads,
}

impl FakeSite {
    async fn start() -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let uploads = Uploads::default();
        let router = Router::new().fallback(respond).with_state(uploads.clone());
        tokio::spawn(async move { axum::serve(listener, router).await });
        Self { url, uploads }
    }
}

async fn respond(
    State(uploads): State<Uploads>,
    method: Method,
    OriginalUri(uri): OriginalUri,
    body: Bytes,
) -> Response {
    if method == Method::PUT {
        uploads.lock().unwrap().push((uri.path().into(), body));
        return StatusCode::OK.into_response();
    }
    let image = |body: &'static str| ([(header::CONTENT_TYPE, "image/jpeg")], body).into_response();
    match uri.path() {
        "/pie" => Html(PIE).into_response(),
        "/redirect" => (StatusCode::FOUND, [(header::LOCATION, "/pie?ref=1")]).into_response(),
        "/loop" => (StatusCode::FOUND, [(header::LOCATION, "/loop")]).into_response(),
        "/about" => Html("<title>About us</title>").into_response(),
        "/small.jpg" => image("small"),
        "/large.jpg" => image("much larger"),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn setup() -> (TestDb, Account, FakeSite, TestApp) {
    let db = TestDb::new().await;
    let account = create_account(&db, "a@example.com").await;
    let site = FakeSite::start().await;
    let app = TestApp::for_import(&db, &site.url).with_session(&login(&db, account.user_id).await);
    (db, account, site, app)
}

fn pluck(items: &Value, keys: &[&str]) -> Value {
    let pluck = |item: &Value| keys.iter().map(|key| item[*key].clone()).collect::<Value>();
    items.as_array().unwrap().iter().map(pluck).collect()
}

#[tokio::test]
async fn creates_by_name() {
    let (_db, account, _site, app) = setup().await;
    let response = app
        .post(URL, json!({"team": account.team_id, "name": "  Soup "}))
        .await;
    assert_eq!(response.status, StatusCode::OK);
    let recipe = response.json();
    assert_eq!(recipe["name"], "Soup");
    assert_eq!(recipe["ingredients"], json!([]));
    assert_eq!(
        pluck(&recipe["timelineItems"], &["action"]),
        json!([["created"]])
    );
    assert_eq!(recipe["versions"].as_array().unwrap().len(), 1);

    let uri = format!("{URL}{}/", recipe["id"]);
    assert_eq!(app.get(&uri).await.json(), recipe);
}

#[tokio::test]
async fn imports_from_url() {
    let (db, account, site, app) = setup().await;
    let response = app
        .post(
            URL,
            json!({"team": account.team_id, "from_url": format!("{}/redirect", site.url)}),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK);
    let recipe = response.json();
    assert_eq!(recipe["name"], "Apple Pie");
    assert_eq!(recipe["author"], "Ann");
    assert_eq!(recipe["servings"], "8");
    assert_eq!(recipe["time"], "1 hour, 30 mins");
    assert_eq!(recipe["source"], format!("{}/pie", site.url));
    assert_eq!(
        pluck(&recipe["sections"], &["title", "position"]),
        json!([["Crust", "!"], ["Filling", "#"]])
    );
    assert_eq!(
        pluck(
            &recipe["ingredients"],
            &["quantity", "name", "description", "position"]
        ),
        json!([
            ["2 cups", "flour", "sifted", "\""],
            ["6", "apples", "", "$"]
        ])
    );
    assert_eq!(
        pluck(&recipe["steps"], &["text", "position"]),
        json!([["Mix.", "!"], ["Bake.", "\""]])
    );
    let version = &recipe["versions"][0];
    // sections are listed with the ingredients
    assert_eq!(version["ingredients"].as_array().unwrap().len(), 4);

    let row = query_one(
        &db,
        "SELECT u.key, u.content_type, u.completed, u.scraped_by_id, u.recipe_id,
                s.url, s.parsed->>'title', s.parsed->>'image'
         FROM core_recipe r
         JOIN core_upload u ON u.id = r.primary_image_id
         JOIN scrape s ON s.id = r.scrape_id",
        &[],
    )
    .await;
    let key: String = row.get(0);
    assert!(
        key.starts_with("scraper/") && key.ends_with(".jpg"),
        "{key}"
    );
    assert_eq!(row.get::<_, String>(1), "image/jpeg");
    assert!(row.get::<_, bool>(2));
    assert_eq!(row.get::<_, i32>(3), account.user_id);
    assert_eq!(json!(row.get::<_, i32>(4)), recipe["id"]);
    assert_eq!(row.get::<_, String>(5), format!("{}/redirect", site.url));
    assert_eq!(row.get::<_, String>(6), "Apple Pie Recipe");
    assert_eq!(row.get::<_, String>(7), format!("{}/large.jpg", site.url));
    assert_eq!(
        *site.uploads.lock().unwrap(),
        [(format!("/test-bucket/{key}"), Bytes::from("much larger"))]
    );
}

#[tokio::test]
async fn does_not_import_twice() {
    let (db, account, site, app) = setup().await;
    let other_team = create_team(&db, "Other").await;
    for (team_id, name) in [(other_team, "Theirs"), (account.team_id, "Ours")] {
        let id = create_recipe(&db, team_id, name).await;
        execute(
            &db,
            "UPDATE core_recipe SET source = $2 WHERE id = $1",
            &[&id, &format!("{}/pie", site.url)],
        )
        .await;
    }
    let response = app
        .post(
            URL,
            json!({"team": account.team_id, "from_url": format!("{}/pie?foo=1#recipe", site.url)}),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["name"], "Ours");
    assert!(site.uploads.lock().unwrap().is_empty());
}

#[tokio::test]
async fn imports_from_html_without_fetching_the_page() {
    let (db, account, site, app) = setup().await;
    let url = format!("{}/missing", site.url);
    let response = app
        .post(
            URL,
            json!({"team": account.team_id, "from_url": url, "html": format!("\0{PIE}")}),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK);
    let recipe = response.json();
    assert_eq!(recipe["name"], "Apple Pie");
    assert_eq!(recipe["source"], format!("{}/pie", site.url));
    assert_eq!(
        pluck(&recipe["sections"], &["title"]),
        json!([["Crust"], ["Filling"]])
    );
    assert_eq!(
        pluck(&recipe["steps"], &["text"]),
        json!([["Mix."], ["Bake."]])
    );

    let row = query_one(&db, "SELECT url, html FROM scrape", &[]).await;
    assert_eq!(row.get::<_, String>(0), url);
    assert_eq!(row.get::<_, String>(1), PIE);
    let uploads = site.uploads.lock().unwrap();
    assert_eq!(uploads.len(), 1);
    assert_eq!(uploads[0].1, "much larger");
}

#[tokio::test]
async fn does_not_import_html_twice() {
    let (db, account, site, app) = setup().await;
    let params = json!({
        "team": account.team_id,
        "from_url": format!("{}/missing", site.url),
        "html": PIE,
    });
    let first = app.post(URL, params.clone()).await;
    assert_eq!(first.status, StatusCode::OK);
    let second = app.post(URL, params).await;
    assert_eq!(second.status, StatusCode::OK);
    assert_eq!(second.json()["id"], first.json()["id"]);
    assert_eq!(count(&db, "SELECT count(*) FROM core_recipe", &[]).await, 1);
}

#[tokio::test]
async fn reports_html_it_cannot_import() {
    let (db, account, _site, app) = setup().await;
    let no_recipe = "<title>About us</title>";
    for (params, code) in [
        (
            json!({"from_url": "https://example.com/about", "html": no_recipe}),
            "invalid_url",
        ),
        (
            json!({"from_url": "file:///pie.html", "html": PIE}),
            "invalid_url",
        ),
        (json!({"html": PIE}), "validation_error"),
        (json!({"html": PIE, "name": "Pie"}), "validation_error"),
    ] {
        let mut body = params.clone();
        body["team"] = json!(account.team_id);
        let response = app.post(URL, body).await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{params}");
        assert_eq!(response.json()["error"]["code"], code, "{params}");
    }
    assert_eq!(count(&db, "SELECT count(*) FROM core_recipe", &[]).await, 0);
}

#[tokio::test]
async fn limits_html_size() {
    let (_db, account, site, app) = setup().await;
    let post = async |padding: usize| {
        let html = format!("{PIE}<!--{}-->", "a".repeat(padding));
        app.post(
            URL,
            json!({"team": account.team_id, "from_url": format!("{}/missing", site.url), "html": html}),
        )
        .await
    };
    assert_eq!(post(3 * 1024 * 1024).await.status, StatusCode::OK);

    let response = post(10 * 1024 * 1024).await;
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "validation_error");
}

#[tokio::test]
async fn reports_urls_it_cannot_import() {
    let (db, account, site, app) = setup().await;
    for (url, code) in [
        (format!("{}/about", site.url), "invalid_url"),
        ("https://".into(), "invalid_url"),
        ("file:///etc/passwd".into(), "invalid_url"),
        (format!("{}/missing", site.url), "connection_error"),
        (format!("{}/loop", site.url), "connection_error"),
        ("http://127.0.0.1:1/".into(), "connection_error"),
    ] {
        let response = app
            .post(URL, json!({"team": account.team_id, "from_url": url}))
            .await;
        assert_eq!(response.status, StatusCode::BAD_REQUEST, "{url}");
        assert_eq!(response.json()["error"]["code"], code, "{url}");
    }
    let count: i64 = query_one(&db, "SELECT count(*) FROM core_recipe", &[])
        .await
        .get(0);
    assert_eq!(count, 0);
}

#[tokio::test]
async fn does_not_fetch_private_addresses() {
    let (db, account, site, _) = setup().await;
    let app = TestApp::new(&db).with_session(&format!("testsession{:021}", account.user_id));
    let response = app
        .post(
            URL,
            json!({"team": account.team_id, "from_url": format!("{}/pie", site.url)}),
        )
        .await;
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "invalid_url");
}

#[tokio::test]
async fn requires_team_membership_and_a_name() {
    let (db, account, _site, app) = setup().await;
    let other_team = create_team(&db, "Other").await;
    let response = app
        .post(URL, json!({"team": other_team, "name": "Soup"}))
        .await;
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "unknown_team");

    let response = app.post(URL, json!({"team": account.team_id})).await;
    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "validation_error");
}
