//! The background jobs.

use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::common::{
    Account, TestDb, count, create_account, create_recipe, execute, insert_ingredient,
    insert_upload, query_one,
};
use axum::Router;
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use image::RgbImage;
use recipeyak::jobs::algolia::Algolia;
use recipeyak::jobs::image_placeholders::{backfill, placeholder};
use recipeyak::jobs::search_sync::{sync, watch};
use recipeyak::jobs::{monitored, remove_old_checklists};
use sentry::protocol::{EnvelopeItem, MonitorConfig, MonitorIntervalUnit, MonitorSchedule};
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::time::timeout;

async fn serve(router: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, router).await });
    url
}

struct FakeAlgolia {
    url: String,
    down: Arc<AtomicBool>,
    batches: mpsc::UnboundedReceiver<Vec<Value>>,
}

impl FakeAlgolia {
    async fn start() -> Self {
        let down = Arc::new(AtomicBool::new(false));
        let (sender, batches) = mpsc::unbounded_channel();
        let respond =
            |State((down, sender)): State<(Arc<AtomicBool>, mpsc::UnboundedSender<Vec<Value>>)>,
             headers: HeaderMap,
             axum::Json(body): axum::Json<Value>| async move {
                assert_eq!(headers["x-algolia-application-id"], "APPID");
                assert_eq!(headers["x-algolia-api-key"], "adminkey");
                if down.load(Ordering::Relaxed) {
                    return StatusCode::SERVICE_UNAVAILABLE;
                }
                sender
                    .send(body["requests"].as_array().unwrap().clone())
                    .unwrap();
                StatusCode::OK
            };
        let url = serve(
            Router::new()
                .route("/1/indexes/recipes/batch", post(respond))
                .with_state((down.clone(), sender)),
        )
        .await;
        Self { url, down, batches }
    }

    fn client(&self) -> Algolia {
        self.client_with_hosts(vec![self.url.clone()])
    }

    fn client_with_hosts(&self, hosts: Vec<String>) -> Algolia {
        Algolia::with_base_urls("APPID", "adminkey", hosts).unwrap()
    }

    async fn next_batch(&mut self) -> Vec<Value> {
        timeout(Duration::from_secs(10), self.batches.recv())
            .await
            .expect("algolia wasn't updated")
            .unwrap()
    }
}

async fn queued(db: &TestDb) -> i64 {
    count(db, "SELECT count(*) FROM recipe_index_queue", &[]).await
}

#[tokio::test]
async fn sync_sends_changed_and_deleted_recipes() {
    let db = TestDb::new().await;
    let Account { team_id, .. } = create_account(&db, "j@example.com").await;
    let unchanged_id = create_recipe(&db, team_id, "Unchanged").await;
    let deleted_id = create_recipe(&db, team_id, "Deleted").await;
    execute(&db, "DELETE FROM recipe_index_queue", &[]).await;
    let recipe_id = create_recipe(&db, team_id, "Apple Pie").await;
    insert_ingredient(&db, recipe_id, "2", "apples", "0").await;
    execute(&db, "DELETE FROM core_recipe WHERE id = $1", &[&deleted_id]).await;
    let mut algolia = FakeAlgolia::start().await;

    let client = db.get().await.unwrap();
    sync(&client, &algolia.client(), false).await.unwrap();

    let batch = algolia.next_batch().await;
    let [save, delete] = batch.as_slice() else {
        panic!("expected a save and a delete, not {batch:?}");
    };
    assert_eq!(save["action"], "addObject");
    assert_eq!(save["body"]["objectID"], recipe_id);
    assert_eq!(save["body"]["name"], "Apple Pie");
    assert_eq!(save["body"]["team_id"], team_id);
    assert_eq!(
        save["body"]["ingredients"][0]["quantity_name_description"],
        "2 apples, "
    );
    assert_eq!(
        delete,
        &json!({"action": "deleteObject", "body": {"objectID": deleted_id.to_string()}})
    );
    assert_eq!(queued(&db).await, 0);

    sync(&client, &algolia.client(), true).await.unwrap();
    let ids: Vec<Value> = algolia
        .next_batch()
        .await
        .iter()
        .map(|request| request["body"]["objectID"].clone())
        .collect();
    assert_eq!(ids.len(), 2);
    assert!(ids.contains(&unchanged_id.into()) && ids.contains(&recipe_id.into()));
}

#[tokio::test]
async fn sync_keeps_the_queue_when_algolia_fails() {
    let db = TestDb::new().await;
    let Account { team_id, .. } = create_account(&db, "j@example.com").await;
    create_recipe(&db, team_id, "Apple Pie").await;
    let algolia = FakeAlgolia::start().await;
    algolia.down.store(true, Ordering::Relaxed);

    let client = db.get().await.unwrap();
    let result = sync(&client, &algolia.client(), false).await;

    assert!(result.is_err());
    assert_ne!(queued(&db).await, 0);
}

#[tokio::test]
async fn sync_uses_another_host_when_one_is_down() {
    let db = TestDb::new().await;
    let Account { team_id, .. } = create_account(&db, "j@example.com").await;
    create_recipe(&db, team_id, "Apple Pie").await;
    let down = FakeAlgolia::start().await;
    down.down.store(true, Ordering::Relaxed);
    let mut algolia = FakeAlgolia::start().await;

    let client = db.get().await.unwrap();
    let hosts = vec![down.url.clone(), algolia.url.clone()];
    sync(&client, &algolia.client_with_hosts(hosts), false)
        .await
        .unwrap();

    assert_eq!(algolia.next_batch().await[0]["body"]["name"], "Apple Pie");
}

#[tokio::test]
async fn watch_syncs_queued_recipes_then_changes() {
    let db = TestDb::new().await;
    let Account { team_id, .. } = create_account(&db, "j@example.com").await;
    let recipe_id = create_recipe(&db, team_id, "Apple Pie").await;
    let mut algolia = FakeAlgolia::start().await;
    let client = algolia.client();
    let url = db.url();
    let watching = tokio::spawn(async move { watch(&url, &client).await });

    assert_eq!(algolia.next_batch().await[0]["body"]["name"], "Apple Pie");

    execute(
        &db,
        "UPDATE core_recipe SET name = 'Pear Pie' WHERE id = $1",
        &[&recipe_id],
    )
    .await;
    assert_eq!(algolia.next_batch().await[0]["body"]["name"], "Pear Pie");

    // systemd restarts it when it exits.
    execute(
        &db,
        "SELECT pg_terminate_backend(pid) FROM pg_stat_activity
         WHERE datname = current_database() AND pid <> pg_backend_pid()",
        &[],
    )
    .await;
    let result = timeout(Duration::from_secs(10), watching).await;
    assert!(result.expect("still running").unwrap().is_err());
}

#[tokio::test]
async fn watch_exits_when_the_connection_dies_during_a_query() {
    let db = TestDb::new().await;
    let algolia = FakeAlgolia::start().await;
    let client = algolia.client();
    let url = db.url();
    let locker = db.get().await.unwrap();
    locker
        .batch_execute("BEGIN; LOCK TABLE recipe_index_queue IN ACCESS EXCLUSIVE MODE")
        .await
        .unwrap();
    let watching = tokio::spawn(async move { watch(&url, &client).await });

    // Not on `locker`, since a transaction keeps seeing the same pg_stat_activity.
    let terminate = "SELECT count(pg_terminate_backend(pid)) FROM pg_stat_activity
        WHERE datname = current_database() AND wait_event_type = 'Lock'";
    timeout(Duration::from_secs(10), async {
        while count(&db, terminate, &[]).await == 0 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("never queried the queue");

    let result = timeout(Duration::from_secs(10), watching).await;
    assert!(result.expect("still running").unwrap().is_err());
}

#[tokio::test]
async fn deletes_only_old_checklists() {
    let db = TestDb::new().await;
    let Account { team_id, .. } = create_account(&db, "j@example.com").await;
    let old = create_recipe(&db, team_id, "Old").await;
    let recent = create_recipe(&db, team_id, "Recent").await;
    // The second recipe has an old check too, but someone's still cooking it.
    for (recipe_id, hours) in [(old, 30), (old, 25), (recent, 30), (recent, 1)] {
        let ingredient_id =
            insert_ingredient(&db, recipe_id, "1", "apple", &hours.to_string()).await;
        execute(
            &db,
            "INSERT INTO recipe_cook_checklist_check
                (created, modified, checked, ingredient_id, recipe_id)
             VALUES (now(), now() - make_interval(hours => $3), true, $1, $2)",
            &[&ingredient_id, &recipe_id, &hours],
        )
        .await;
    }

    remove_old_checklists(&db.get().await.unwrap())
        .await
        .unwrap();

    let sql = "SELECT count(*) FROM recipe_cook_checklist_check WHERE recipe_id = $1";
    assert_eq!(count(&db, sql, &[&old]).await, 0);
    assert_eq!(count(&db, sql, &[&recent]).await, 2);
}

const ROTATED_JPEG: &[u8] = include_bytes!("../fixtures/images/rotated.jpg");

fn decode(data_url: &str) -> RgbImage {
    let jpeg = data_url.strip_prefix("data:image/jpg;base64,").unwrap();
    image::ImageReader::new(Cursor::new(STANDARD.decode(jpeg).unwrap()))
        .with_guessed_format()
        .unwrap()
        .decode()
        .unwrap()
        .into_rgb8()
}

fn is_red(image: &RgbImage, x: u32, y: u32) -> bool {
    let [red, _, blue] = image.get_pixel(x, y).0;
    red > blue
}

/// The fixtures are 80x60, red on the left and blue on the right.
#[test]
fn makes_placeholders() {
    let images: [(&str, &[u8]); 6] = [
        ("avif", include_bytes!("../fixtures/images/photo.avif")),
        (
            "10-bit avif",
            include_bytes!("../fixtures/images/photo-10bit.avif"),
        ),
        ("heic", include_bytes!("../fixtures/images/photo.heic")),
        ("jp2", include_bytes!("../fixtures/images/photo.jp2")),
        ("webp", include_bytes!("../fixtures/images/photo.webp")),
        ("png", include_bytes!("../fixtures/images/transparent.png")),
    ];
    for (format, bytes) in images {
        let image = decode(&placeholder(bytes).unwrap());
        assert_eq!(image.dimensions(), (42, 32), "{format}");
        assert!(is_red(&image, 5, 16) && !is_red(&image, 37, 16), "{format}");
    }
}

/// Phones save photos sideways, with a tag saying how to turn them.
#[test]
fn placeholders_are_the_right_way_up() {
    let image = decode(&placeholder(ROTATED_JPEG).unwrap());
    assert_eq!(image.dimensions(), (32, 42));
    assert!(is_red(&image, 16, 5) && !is_red(&image, 16, 37));
}

#[tokio::test]
async fn one_bad_image_does_not_stop_the_others() {
    let db = TestDb::new().await;
    let Account {
        team_id, user_id, ..
    } = create_account(&db, "j@example.com").await;
    let recipe_id = create_recipe(&db, team_id, "Apple Pie").await;
    let mut ids = Vec::new();
    for key in ["photo 1.jpg", "missing.jpg", "document.jpg"] {
        let id = insert_upload(&db, user_id, key).await;
        execute(
            &db,
            "UPDATE core_upload SET completed = true, background_url = NULL,
                content_type = 'image/jpeg', recipe_id = $2 WHERE id = $1",
            &[&id, &recipe_id],
        )
        .await;
        ids.push(id);
    }
    let cdn = serve(
        Router::new().fallback(get(|OriginalUri(uri): OriginalUri| async move {
            match uri.path() {
                "/photo%201.jpg" => Ok(ROTATED_JPEG),
                "/document.jpg" => Ok(b"%PDF-1.7".as_slice()),
                _ => Err(StatusCode::NOT_FOUND),
            }
        })),
    )
    .await;

    backfill(&db.get().await.unwrap(), &cdn.parse().unwrap())
        .await
        .unwrap();

    let mut has_placeholder = Vec::new();
    for id in ids {
        let sql = "SELECT background_url IS NOT NULL FROM core_upload WHERE id = $1";
        has_placeholder.push(query_one(&db, sql, &[&id]).await.get::<_, bool>(0));
    }
    assert_eq!(has_placeholder, [true, false, false]);
}

#[test]
fn reports_to_sentry_monitors() {
    let config = MonitorConfig {
        schedule: MonitorSchedule::Interval {
            value: 1,
            unit: MonitorIntervalUnit::Hour,
        },
        checkin_margin: Some(60),
        max_runtime: Some(10),
        timezone: None,
        failure_issue_threshold: None,
        recovery_threshold: None,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let envelopes = sentry::test::with_captured_envelopes(|| {
        let job = async { Err(anyhow::anyhow!("broken")) };
        let result = runtime.block_on(monitored("my-job", config, job));
        assert!(result.is_err());
    });

    let check_ins: Vec<Value> = envelopes
        .iter()
        .flat_map(|envelope| envelope.items())
        .filter_map(|item| match item {
            EnvelopeItem::MonitorCheckIn(check_in) => serde_json::to_value(check_in).ok(),
            _ => None,
        })
        .collect();
    let [start, end] = check_ins.as_slice() else {
        panic!("expected two check-ins, not {check_ins:?}");
    };
    assert_eq!(start["monitor_slug"], "my-job");
    assert_eq!(start["status"], "in_progress");
    assert_eq!(
        start["monitor_config"]["schedule"],
        json!({"type": "interval", "value": 1, "unit": "hour"})
    );
    assert_eq!(end["status"], "error");
    assert_eq!(end["check_in_id"], start["check_in_id"]);
}
