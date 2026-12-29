//! Shared setup for integration tests.
//!
//! Each test gets an empty database from `TestDb::new`, with the
//! migrations applied. Creating one is slow, so they are kept and reused by
//! later tests.

use std::fmt::Write as _;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, Method, Request, StatusCode, header};
use axum::routing::post;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use chrono::NaiveDate;
use deadpool_postgres::{Manager, Pool};
use lettre::transport::stub::AsyncStubTransport;
use recipeyak::AppState;
use recipeyak::config::Config;
use recipeyak::db::DbPool;
use recipeyak::email::Mailer;
use recipeyak::migrations;
use recipeyak::storage::S3;
use recipeyak::versioning::{save_note_version, save_recipe_version};
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::sync::OnceCell;
use tokio_postgres::error::SqlState;
use tokio_postgres::types::ToSql;
use tokio_postgres::{Client, NoTls, Row};
use tower::ServiceExt;

const PASSWORD: &str = "pbkdf2_sha256$1$salt$hash";

/// Server to create the per-test databases on.
fn database_url() -> String {
    std::env::var("RECIPEYAK_RS_DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres@localhost:5432/postgres".into())
}

/// URL of another database on that server.
pub fn url(database: &str) -> String {
    let mut url: url::Url = database_url().parse().unwrap();
    url.set_path(database);
    url.into()
}

pub async fn connect(config: &tokio_postgres::Config) -> Client {
    let (client, connection) = config.connect(NoTls).await.unwrap();
    tokio::spawn(connection);
    client
}

pub async fn admin() -> Client {
    connect(&database_url().parse().unwrap()).await
}

/// Identifies the migrations in database names, so changing them makes new ones.
fn schema_hash() -> String {
    let mut hasher = DefaultHasher::new();
    for migration in migrations::migrator().iter() {
        migration.checksum.hash(&mut hasher);
    }
    format!("{:016x}", hasher.finish())
}

/// Name of a database with the migrations applied, which the databases tests run in
/// are cloned from.
async fn template() -> &'static str {
    static TEMPLATE: OnceCell<String> = OnceCell::const_new();
    TEMPLATE.get_or_init(create_template).await
}

async fn create_template() -> String {
    let name = format!("recipeyak_test_template_{}", schema_hash());

    let admin = admin().await;
    let exists = admin
        .query_opt("SELECT 1 FROM pg_database WHERE datname = $1", &[&name])
        .await
        .unwrap()
        .is_some();
    if exists {
        return name;
    }

    // Migrate under a scratch name and rename it into place, so other
    // test binaries never clone a half-migrated template.
    let scratch = format!("{name}_{}", std::process::id());
    // Left behind if an earlier run with the same pid was interrupted.
    admin
        .batch_execute(&format!("DROP DATABASE IF EXISTS {scratch}"))
        .await
        .unwrap();
    admin
        .batch_execute(&format!("CREATE DATABASE {scratch}"))
        .await
        .unwrap();
    migrations::run(&url(&scratch)).await.unwrap();

    let renamed = admin
        .batch_execute(&format!("ALTER DATABASE {scratch} RENAME TO {name}"))
        .await;
    if renamed.is_err() {
        // Another test binary created it first.
        admin
            .batch_execute(&format!("DROP DATABASE {scratch}"))
            .await
            .unwrap();
    }
    name
}

/// Delete every row, skipping foreign key checks so order doesn't matter.
const EMPTY_TABLES: &str = "
    SET session_replication_role = replica;
    DO $$
    DECLARE name text;
    BEGIN
        FOR name IN SELECT tablename FROM pg_tables WHERE schemaname = 'public' LOOP
            EXECUTE format('DELETE FROM public.%I', name);
        END LOOP;
    END $$;
";

/// A database used by one test at a time, until the test's `TestDb` and every
/// `TestApp` using it are gone.
#[derive(Clone)]
pub struct TestDb(Arc<Database>);

struct Database {
    name: String,
    pool: Pool,
    /// Holds an advisory lock on the database. Postgres releases it when the
    /// test disconnects, even if it crashed.
    _lock: Client,
}

impl TestDb {
    pub async fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        // Spread out concurrent tests so they rarely try a locked database.
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let mut slot = NEXT.fetch_add(1, Ordering::Relaxed) % threads;
        loop {
            let name = format!("recipeyak_test_{}_{slot}", schema_hash());
            let mut config: tokio_postgres::Config = database_url().parse().unwrap();
            // Losing test data in a crash is fine, so don't wait for the disk.
            config.dbname(&name).options("-c synchronous_commit=off");
            let client = match config.connect(NoTls).await {
                Ok((client, connection)) => {
                    tokio::spawn(connection);
                    client
                }
                Err(err) if err.code() == Some(&SqlState::INVALID_CATALOG_NAME) => {
                    create_database(&name).await;
                    continue;
                }
                Err(err) => panic!("failed to connect to {name}: {err:?}"),
            };
            // Advisory locks are scoped to the current database.
            let locked: bool = client
                .query_one("SELECT pg_try_advisory_lock(1)", &[])
                .await
                .unwrap()
                .get(0);
            if !locked {
                slot += 1;
                continue;
            }
            // Before the test rather than after, in case the last one crashed.
            client.batch_execute(EMPTY_TABLES).await.unwrap();
            let pool = Pool::builder(Manager::new(config, NoTls)).build().unwrap();
            return Self(Arc::new(Database {
                name,
                pool,
                _lock: client,
            }));
        }
    }

    /// For code that opens its own connection.
    pub fn url(&self) -> String {
        url(&self.0.name)
    }
}

async fn create_database(name: &str) {
    let template = template().await;
    let created = admin()
        .await
        .batch_execute(&format!("CREATE DATABASE {name} TEMPLATE {template}"))
        .await;
    if let Err(err) = created {
        // Another test created it first.
        let exists = [SqlState::DUPLICATE_DATABASE, SqlState::UNIQUE_VIOLATION];
        assert!(
            err.code().is_some_and(|code| exists.contains(code)),
            "failed to create {name}: {err:?}"
        );
    }
}

impl Deref for TestDb {
    type Target = Pool;

    fn deref(&self) -> &Pool {
        &self.0.pool
    }
}

pub async fn execute(pool: &Pool, sql: &str, params: &[&(dyn ToSql + Sync)]) {
    let client = pool.get().await.unwrap();
    client.execute(sql, params).await.unwrap();
}

pub async fn query_one(pool: &Pool, sql: &str, params: &[&(dyn ToSql + Sync)]) -> Row {
    let client = pool.get().await.unwrap();
    client.query_one(sql, params).await.unwrap()
}

/// A date from a literal like "2030-01-06".
#[track_caller]
pub fn date(s: &str) -> NaiveDate {
    s.parse().expect("a YYYY-MM-DD date")
}

/// Run an `INSERT ... RETURNING id`.
pub async fn insert(pool: &Pool, sql: &str, params: &[&(dyn ToSql + Sync)]) -> i32 {
    let client = pool.get().await.unwrap();
    client.query_one(sql, params).await.unwrap().get(0)
}

pub const HOST: &str = "recipeyak.test";

/// The captcha token `start_fake_turnstile` accepts.
pub const TURNSTILE_TOKEN: &str = "solved";

/// Cloudflare's siteverify API. Returns its URL.
fn start_fake_turnstile() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let listener = tokio::net::TcpListener::from_std(listener).unwrap();
    let router = Router::new().route(
        "/",
        post(|axum::Json(body): axum::Json<Value>| async move {
            let success =
                body["secret"] == "turnstile-secret" && body["response"] == TURNSTILE_TOKEN;
            axum::Json(serde_json::json!({
                "success": success,
                "hostname": "recipeyak.com",
                "action": "signup",
            }))
        }),
    );
    tokio::spawn(async move { axum::serve(listener, router).await });
    url
}

const ABLY_API_KEY: &str = "app.key:secret";

/// Sends requests to the app, as the user whose session it was given with
/// [`TestApp::with_session`] or anonymously.
#[derive(Clone)]
pub struct TestApp {
    router: Router,
    session_key: Option<String>,
    /// Sent with every request.
    headers: Vec<(&'static str, &'static str)>,
    pub ably: FakeAbly,
    mail: AsyncStubTransport,
    /// Keeps the database around while the app is.
    _db: TestDb,
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Vec<u8>,
}

impl TestResponse {
    /// The value of the session cookie it sets.
    #[track_caller]
    pub fn session_cookie(&self) -> String {
        let cookie = self.headers[header::SET_COOKIE].to_str().unwrap();
        let value = cookie.strip_prefix("sessionid=").unwrap();
        value.split(';').next().unwrap().to_string()
    }

    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap_or_else(|err| {
            panic!(
                "response is not JSON ({err}): {}",
                String::from_utf8_lossy(&self.body)
            )
        })
    }
}

impl TestApp {
    pub fn new(db: &TestDb) -> Self {
        Self::build(db, None, false)
    }

    /// An app that can import recipes from sites on localhost, and uploads
    /// their images to the S3 at `s3_url`.
    pub fn for_import(db: &TestDb, s3_url: &str) -> Self {
        Self::build(db, Some(s3_url.to_owned()), true)
    }

    fn build(db: &TestDb, s3_url: Option<String>, scrape_private_addresses: bool) -> Self {
        let ably = FakeAbly::start();
        let mail = AsyncStubTransport::new_ok();
        let config = Config {
            database_url: String::new(),
            storage_url: "https://images.test".parse().unwrap(),
            s3: S3::new("test-bucket".into(), "AKIDEXAMPLE", "secret", s3_url),
            port: 0,
            ably_api_key: Some(ABLY_API_KEY.into()),
            ably_url: ably.url.parse().unwrap(),
            algolia_application_id: "APPID".into(),
            algolia_search_api_key: "searchkey".into(),
            image_transform: recipeyak::config::ImageTransform::Twicpics,
            secure_cookies: true,
            smtp: None,
            turnstile_secret_key: Some("turnstile-secret".into()),
            turnstile_url: start_fake_turnstile().parse().unwrap(),
            scrape_private_addresses,
        };
        let state = AppState {
            pool: DbPool::new((**db).clone()),
            config: Arc::new(config),
            http: reqwest::Client::new(),
            mailer: Mailer::Stub(mail.clone()),
        };
        Self {
            router: recipeyak::app(state),
            session_key: None,
            headers: Vec::new(),
            ably,
            mail,
            _db: db.clone(),
        }
    }

    /// The same app, sending requests with this session cookie.
    pub fn with_session(&self, session_key: &str) -> Self {
        Self {
            session_key: Some(session_key.into()),
            ..self.clone()
        }
    }

    /// The same app, logged in with the session cookie from a response.
    #[track_caller]
    pub fn with_session_from(&self, response: &TestResponse) -> Self {
        self.with_session(&response.session_cookie())
    }

    /// The same app, sending requests with this header.
    pub fn with_header(&self, name: &'static str, value: &'static str) -> Self {
        let mut app = self.clone();
        app.headers.push((name, value));
        app
    }

    /// The emails sent, headers included.
    pub async fn emails(&self) -> Vec<String> {
        let messages = self.mail.messages().await;
        messages.into_iter().map(|(_, message)| message).collect()
    }

    pub async fn get(&self, uri: &str) -> TestResponse {
        self.request(Method::GET, uri, None).await
    }

    pub async fn post(&self, uri: &str, body: Value) -> TestResponse {
        self.request(Method::POST, uri, Some(body)).await
    }

    pub async fn patch(&self, uri: &str, body: Value) -> TestResponse {
        self.request(Method::PATCH, uri, Some(body)).await
    }

    pub async fn delete(&self, uri: &str) -> TestResponse {
        self.request(Method::DELETE, uri, None).await
    }

    pub async fn head(&self, uri: &str) -> TestResponse {
        self.request(Method::HEAD, uri, None).await
    }

    /// A POST with a body that isn't necessarily JSON.
    pub async fn post_raw(
        &self,
        uri: &str,
        content_type: Option<&str>,
        body: &str,
    ) -> TestResponse {
        self.send(Method::POST, uri, content_type, body.to_owned().into())
            .await
    }

    async fn request(&self, method: Method, uri: &str, body: Option<Value>) -> TestResponse {
        match body {
            Some(body) => {
                self.send(
                    method,
                    uri,
                    Some("application/json"),
                    body.to_string().into(),
                )
                .await
            }
            None => self.send(method, uri, None, Body::empty()).await,
        }
    }

    async fn send(
        &self,
        method: Method,
        uri: &str,
        content_type: Option<&str>,
        body: Body,
    ) -> TestResponse {
        let mut request = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::HOST, HOST);
        if let Some(key) = &self.session_key {
            request = request.header(header::COOKIE, format!("sessionid={key}"));
        }
        for (name, value) in &self.headers {
            request = request.header(*name, *value);
        }
        if let Some(content_type) = content_type {
            request = request.header(header::CONTENT_TYPE, content_type);
        }
        let response = self
            .router
            .clone()
            .oneshot(request.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        TestResponse {
            status,
            headers,
            body,
        }
    }
}

/// A message published to Ably's REST API.
#[derive(Debug, Clone)]
pub struct Published {
    pub path: String,
    pub name: String,
    /// The message's `data`, decoded from its JSON string.
    pub data: Value,
}

/// Records what the app publishes to Ably, rejecting requests that aren't
/// authenticated with `ABLY_API_KEY` like Ably does.
#[derive(Clone)]
pub struct FakeAbly {
    url: String,
    published: Arc<Mutex<Vec<Published>>>,
}

impl FakeAbly {
    fn start() -> Self {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let listener = tokio::net::TcpListener::from_std(listener).unwrap();
        let published = Arc::new(Mutex::new(Vec::new()));
        let router = Router::new()
            .fallback(record_publish)
            .with_state(published.clone());
        tokio::spawn(async move { axum::serve(listener, router).await });
        Self { url, published }
    }

    pub fn published(&self) -> Vec<Published> {
        self.published.lock().unwrap().clone()
    }
}

async fn record_publish(
    State(published): State<Arc<Mutex<Vec<Published>>>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    body: Bytes,
) -> StatusCode {
    // Ably uses the API key as basic auth credentials.
    let credentials = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Basic "))
        .and_then(|h| STANDARD.decode(h).ok());
    if credentials.as_deref() != Some(ABLY_API_KEY.as_bytes()) {
        return StatusCode::UNAUTHORIZED;
    }
    let message: Value = serde_json::from_slice(&body).unwrap();
    published.lock().unwrap().push(Published {
        path: uri.path().to_string(),
        name: message["name"].as_str().unwrap().to_string(),
        data: serde_json::from_str(message["data"].as_str().unwrap()).unwrap(),
    });
    StatusCode::CREATED
}

pub async fn create_user(pool: &Pool, email: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_myuser (password, email, created, last_updated, theme, theme_night, theme_mode)
         VALUES ($1, $2, now(), now(), 'light', 'dark', 'single') RETURNING id",
        &[&PASSWORD, &email],
    )
    .await
}

pub async fn create_team(pool: &Pool, name: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_team (name, created, modified) VALUES ($1, now(), now()) RETURNING id",
        &[&name],
    )
    .await
}

pub async fn add_member(pool: &Pool, team_id: i32, user_id: i32) {
    execute(
        pool,
        "INSERT INTO core_membership (team_id, user_id, level, is_active, calendar_sync_enabled, calendar_secret_key, created, modified)
         VALUES ($1, $2, 'admin', true, false, 'secret', now(), now())",
        &[&team_id, &user_id],
    )
    .await;
}

pub async fn create_calendar(pool: &Pool, team_id: i32, name: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_calendar (team_id, name, created, modified) VALUES ($1, $2, now(), now()) RETURNING id",
        &[&team_id, &name],
    )
    .await
}

/// Set the user's selected team and pinned calendar.
pub async fn select_calendar(pool: &Pool, user_id: i32, team_id: i32, calendar_id: i32) {
    execute(
        pool,
        "UPDATE core_myuser SET schedule_team_id = $2, pinned_calendar_id = $3 WHERE id = $1",
        &[&user_id, &team_id, &calendar_id],
    )
    .await;
}

/// A user who is a member of a team, with one of its calendars pinned.
pub struct Account {
    pub user_id: i32,
    pub team_id: i32,
    pub calendar_id: i32,
}

pub async fn create_account(pool: &Pool, email: &str) -> Account {
    let user_id = create_user(pool, email).await;
    let team_id = create_team(pool, "Household").await;
    add_member(pool, team_id, user_id).await;
    let calendar_id = create_calendar(pool, team_id, "Dinners").await;
    select_calendar(pool, user_id, team_id, calendar_id).await;
    Account {
        user_id,
        team_id,
        calendar_id,
    }
}

pub async fn create_recipe(pool: &Pool, team_id: i32, name: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_recipe (team_id, name, created, modified) VALUES ($1, $2, now(), now()) RETURNING id",
        &[&team_id, &name],
    )
    .await
}

pub async fn schedule_recipe(pool: &Pool, account: &Account, recipe_id: i32, on: NaiveDate) -> i32 {
    insert(
        pool,
        "INSERT INTO core_scheduledrecipe (recipe_id, team_id, calendar_id, created_by_id, \"on\", created, modified)
         VALUES ($1, $2, $3, $4, $5, now(), now()) RETURNING id",
        &[&recipe_id, &account.team_id, &account.calendar_id, &account.user_id, &on],
    )
    .await
}

pub fn sha256_hex(input: &str) -> String {
    let digest = Sha256::digest(input.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

pub async fn login(pool: &Pool, user_id: i32) -> String {
    let session_key = format!("testsession{user_id:021}");
    let session_key_hash = sha256_hex(&session_key);
    execute(
        pool,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity, user_id)
         VALUES ($1, '', now() + interval '1 day', now(), $2)",
        &[&session_key_hash, &user_id],
    )
    .await;
    session_key
}

pub async fn set_primary_image(pool: &Pool, recipe_id: i32, key: &str) -> i32 {
    let upload_id: i32 = insert(
        pool,
        "INSERT INTO core_upload (bucket, key, content_type, completed, recipe_id, created, modified)
         VALUES ('test-bucket', $1, 'image/jpeg', true, $2, now(), now()) RETURNING id",
        &[&key, &recipe_id],
    )
    .await;
    execute(
        pool,
        "UPDATE core_recipe SET primary_image_id = $2 WHERE id = $1",
        &[&recipe_id, &upload_id],
    )
    .await;
    upload_id
}

/// The usual starting point: Alice's account, and the app logged in as her.
pub struct Setup {
    pub db: TestDb,
    pub account: Account,
    pub app: TestApp,
}

pub async fn setup() -> Setup {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let session_key = login(&db, account.user_id).await;
    let app = TestApp::new(&db).with_session(&session_key);
    Setup { db, account, app }
}

/// Run a `SELECT count(*) ...`.
pub async fn count(pool: &Pool, sql: &str, params: &[&(dyn ToSql + Sync)]) -> i64 {
    query_one(pool, sql, params).await.get(0)
}

pub async fn insert_ingredient(
    pool: &Pool,
    recipe_id: i32,
    quantity: &str,
    name: &str,
    position: &str,
) -> i32 {
    insert(
        pool,
        "INSERT INTO core_ingredient (recipe_id, quantity, name, description, position, optional, created, modified)
         VALUES ($1, $2, $3, '', $4, false, now(), now()) RETURNING id",
        &[&recipe_id, &quantity, &name, &position],
    )
    .await
}

pub async fn insert_step(pool: &Pool, recipe_id: i32, text: &str, position: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_step (recipe_id, text, position, created, modified)
         VALUES ($1, $2, $3, now(), now()) RETURNING id",
        &[&recipe_id, &text, &position],
    )
    .await
}

pub async fn insert_section(pool: &Pool, recipe_id: i32, title: &str, position: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_section (recipe_id, title, position, created, modified)
         VALUES ($1, $2, $3, now(), now()) RETURNING id",
        &[&recipe_id, &title, &position],
    )
    .await
}

pub async fn insert_note(pool: &Pool, recipe_id: i32, user_id: i32, text: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_note (recipe_id, created_by_id, last_modified_by_id, text, created, modified)
         VALUES ($1, $2, $2, $3, now(), now()) RETURNING id",
        &[&recipe_id, &user_id, &text],
    )
    .await
}

/// A completed upload by the user, not yet attached to anything.
pub async fn insert_upload(pool: &Pool, user_id: i32, key: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_upload (bucket, key, content_type, completed, created_by_id, created, modified)
         VALUES ('test-bucket', $1, 'image/jpeg', true, $2, now(), now()) RETURNING id",
        &[&key, &user_id],
    )
    .await
}

pub async fn insert_reaction(pool: &Pool, note_id: i32, user_id: i32, emoji: &str) -> i32 {
    insert(
        pool,
        "INSERT INTO core_reaction (note_id, created_by_id, emoji, created, modified)
         VALUES ($1, $2, $3, now(), now()) RETURNING id",
        &[&note_id, &user_id, &emoji],
    )
    .await
}

/// The recipe's `RecipeChange`s, oldest first, as (type, before, after).
pub async fn recipe_changes(pool: &Pool, recipe_id: i32) -> Vec<(String, String, String)> {
    let client = pool.get().await.unwrap();
    client
        .query(
            "SELECT change_type, before, after FROM core_recipechange WHERE recipe_id = $1 ORDER BY id",
            &[&recipe_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1), row.get(2)))
        .collect()
}

pub async fn recipe_version_count(pool: &Pool, recipe_id: i32) -> i64 {
    count(
        pool,
        "SELECT count(*) FROM recipe_historical WHERE recipe_id = $1",
        &[&recipe_id],
    )
    .await
}

/// Asserts the app published exactly one `recipe_modified` for the recipe.
#[track_caller]
pub fn assert_recipe_published(app: &TestApp, team_id: i32, recipe_id: i32) {
    let published = app.ably.published();
    assert_eq!(published.len(), 1, "{published:?}");
    assert_eq!(
        published[0].path,
        format!("/channels/team:{team_id}:recipe:{recipe_id}/messages")
    );
    assert_eq!(published[0].name, "recipe_modified");
    assert_eq!(published[0].data, serde_json::json!({"id": recipe_id}));
}

/// Adds a row by the account's user to every table that references a recipe,
/// directly or through its notes, versions or schedule.
pub async fn fill_recipe(pool: &Pool, account: &Account, recipe_id: i32) {
    let ingredient_id = insert_ingredient(pool, recipe_id, "1 cup", "flour", "a").await;
    insert_step(pool, recipe_id, "Mix.", "a").await;
    insert_section(pool, recipe_id, "Batter", "b").await;
    let note_id = insert_note(pool, recipe_id, account.user_id, "Yum").await;
    insert_reaction(pool, note_id, account.user_id, "❤️").await;
    let note_upload_id = insert_upload(pool, account.user_id, "note.jpg").await;
    let recipe_upload_id = insert_upload(pool, account.user_id, "recipe.jpg").await;
    execute(
        pool,
        "UPDATE core_upload SET note_id = $2 WHERE id = $1",
        &[&note_upload_id, &note_id],
    )
    .await;
    execute(
        pool,
        "UPDATE core_upload SET recipe_id = $2 WHERE id = $1",
        &[&recipe_upload_id, &recipe_id],
    )
    .await;
    let scheduled_id = schedule_recipe(pool, account, recipe_id, date("2026-10-05")).await;
    execute(
        pool,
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
        execute(pool, sql, &[&recipe_id, &account.user_id]).await;
    }
    execute(
        pool,
        "INSERT INTO recipe_cook_checklist_check (recipe_id, ingredient_id, checked, created, modified)
         VALUES ($1, $2, true, now(), now())",
        &[&recipe_id, &ingredient_id],
    )
    .await;
    {
        let client = pool.get().await.unwrap();
        save_recipe_version(&**client, recipe_id, Some(account.user_id), None)
            .await
            .unwrap();
        save_note_version(&**client, note_id, account.user_id)
            .await
            .unwrap();
    }
}

pub async fn membership_id(pool: &Pool, team_id: i32, user_id: i32) -> i32 {
    query_one(
        pool,
        "SELECT id FROM core_membership WHERE team_id = $1 AND user_id = $2",
        &[&team_id, &user_id],
    )
    .await
    .get(0)
}
