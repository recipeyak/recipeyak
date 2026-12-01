//! Recipe and note snapshots. Checked against the rows Django's
//! `save_recipe_version` and `save_note_version` write for the same data.

mod common;

use common::{TestDb, create_account, create_recipe, execute, insert, query_one};
use recipeyak::db::DbPool;
use recipeyak::versioning::{save_note_version, save_recipe_version};
use tokio_postgres::Row;

async fn rows(
    db: &TestDb,
    sql: &str,
    params: &[&(dyn tokio_postgres::types::ToSql + Sync)],
) -> Vec<Row> {
    db.get().await.unwrap().query(sql, params).await.unwrap()
}

#[tokio::test]
async fn snapshots_recipe_with_ingredients_sections_and_steps() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    execute(
        &db,
        "UPDATE core_recipe SET author = 'Mark', tags = '{breakfast}' WHERE id = $1",
        &[&recipe_id],
    )
    .await;
    for (name, position) in [("flour", "b"), ("eggs", "a")] {
        execute(
            &db,
            "INSERT INTO core_ingredient (recipe_id, quantity, name, description, position, optional, created, modified)
             VALUES ($1, '1', $2, '', $3, true, now(), now())",
            &[&recipe_id, &name, &position],
        )
        .await;
    }
    let section_id = insert(
        &db,
        "INSERT INTO core_section (recipe_id, title, position, created, modified) VALUES ($1, 'Batter', 'c', now(), now()) RETURNING id",
        &[&recipe_id],
    )
    .await;
    let step_id = insert(
        &db,
        "INSERT INTO core_step (recipe_id, text, position, created, modified) VALUES ($1, 'Mix.', 'a', now(), now()) RETURNING id",
        &[&recipe_id],
    )
    .await;
    let conn = DbPool::new((*db).clone()).get().await.unwrap();

    save_recipe_version(&conn, recipe_id, Some(account.user_id), None)
        .await
        .unwrap();

    let version = query_one(
        &db,
        "SELECT id, team_id, actor_id, name, author, tags FROM recipe_historical WHERE recipe_id = $1",
        &[&recipe_id],
    )
    .await;
    let version_id: i32 = version.get("id");
    assert_eq!(
        version.get::<_, Option<i32>>("team_id"),
        Some(account.team_id)
    );
    assert_eq!(
        version.get::<_, Option<i32>>("actor_id"),
        Some(account.user_id)
    );
    assert_eq!(version.get::<_, String>("name"), "Pancakes");
    assert_eq!(
        version.get::<_, Option<String>>("author").as_deref(),
        Some("Mark")
    );
    assert_eq!(
        version.get::<_, Option<Vec<String>>>("tags"),
        Some(vec!["breakfast".to_string()])
    );
    let ingredients: Vec<(String, bool)> = rows(
        &db,
        "SELECT name, optional FROM ingredient_historical WHERE recipe_historical_id = $1 ORDER BY id",
        &[&version_id],
    )
    .await
    .iter()
    .map(|row| (row.get(0), row.get(1)))
    .collect();
    assert_eq!(
        ingredients,
        [("eggs".to_string(), true), ("flour".to_string(), true)]
    );
    let section = query_one(
        &db,
        "SELECT section_id, title FROM section_historical WHERE recipe_historical_id = $1",
        &[&version_id],
    )
    .await;
    assert_eq!(section.get::<_, i32>(0), section_id);
    assert_eq!(section.get::<_, String>(1), "Batter");
    let step = query_one(
        &db,
        "SELECT step_id, text FROM step_historical WHERE recipe_historical_id = $1",
        &[&version_id],
    )
    .await;
    assert_eq!(step.get::<_, i32>(0), step_id);
    assert_eq!(step.get::<_, String>(1), "Mix.");
}

#[tokio::test]
async fn snapshot_without_actor_at_given_time() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let created = "2024-01-02T03:04:05Z".parse().unwrap();
    let conn = DbPool::new((*db).clone()).get().await.unwrap();

    save_recipe_version(&conn, recipe_id, None, Some(created))
        .await
        .unwrap();

    let version = query_one(
        &db,
        "SELECT actor_id, created FROM recipe_historical WHERE recipe_id = $1",
        &[&recipe_id],
    )
    .await;
    assert_eq!(version.get::<_, Option<i32>>(0), None);
    assert_eq!(version.get::<_, chrono::DateTime<chrono::Utc>>(1), created);
}

#[tokio::test]
async fn missing_recipe_is_an_error() {
    let db = TestDb::new().await;
    let conn = DbPool::new((*db).clone()).get().await.unwrap();

    assert!(save_recipe_version(&conn, 999, None, None).await.is_err());
}

#[tokio::test]
async fn snapshot_rolls_back_with_its_transaction() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let mut conn = DbPool::new((*db).clone()).get().await.unwrap();

    {
        let tx = conn.transaction().await.unwrap();
        save_recipe_version(&tx, recipe_id, None, None)
            .await
            .unwrap();
    }

    let count: i64 = query_one(&db, "SELECT count(*) FROM recipe_historical", &[])
        .await
        .get(0);
    assert_eq!(count, 0);
}

#[tokio::test]
async fn snapshots_note_with_upload_ids() {
    let db = TestDb::new().await;
    let account = create_account(&db, "alice@example.com").await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let note_id = insert(
        &db,
        "INSERT INTO core_note (recipe_id, text, created_by_id, created, modified)
         VALUES ($1, 'So good', $2, now(), now()) RETURNING id",
        &[&recipe_id, &account.user_id],
    )
    .await;
    let mut upload_ids = Vec::new();
    for key in ["a.jpg", "b.jpg"] {
        upload_ids.push(
            insert(
                &db,
                "INSERT INTO core_upload (bucket, key, content_type, completed, note_id, created, modified)
                 VALUES ('b', $1, 'image/jpeg', true, $2, now(), now()) RETURNING id",
                &[&key, &note_id],
            )
            .await,
        );
    }
    let conn = DbPool::new((*db).clone()).get().await.unwrap();

    save_note_version(&conn, note_id, account.user_id)
        .await
        .unwrap();

    let version = query_one(
        &db,
        "SELECT actor_id, text, upload_ids FROM note_historical WHERE note_id = $1",
        &[&note_id],
    )
    .await;
    assert_eq!(version.get::<_, Option<i32>>(0), Some(account.user_id));
    assert_eq!(version.get::<_, String>(1), "So good");
    assert_eq!(version.get::<_, Vec<i32>>(2), upload_ids);
}
