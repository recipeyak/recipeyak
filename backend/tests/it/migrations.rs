use crate::common::{admin, connect, url};
use recipeyak::migrations;
use tokio_postgres::Client;

const BASELINE: &str = include_str!("../../migrations/0001_baseline.sql");

/// An empty database, deleted once the test passes.
struct EmptyDb {
    name: String,
    client: Client,
}

impl EmptyDb {
    async fn new(test: &str) -> Self {
        let name = format!("recipeyak_test_migrations_{test}_{}", std::process::id());
        let admin = admin().await;
        for sql in ["DROP DATABASE IF EXISTS", "CREATE DATABASE"] {
            admin.batch_execute(&format!("{sql} {name}")).await.unwrap();
        }
        let client = connect(&url(&name).parse().unwrap()).await;
        Self { name, client }
    }

    /// One that Django's migrations created, up to `latest`.
    async fn from_django(test: &str, latest: &str) -> Self {
        let db = Self::new(test).await;
        db.client.batch_execute(BASELINE).await.unwrap();
        db.client
            .execute(
                "INSERT INTO django_migrations (app, name, applied) VALUES ('recipeyak', $1, now())",
                &[&latest],
            )
            .await
            .unwrap();
        db
    }

    async fn migrate(&self) -> anyhow::Result<()> {
        migrations::run(&url(&self.name)).await
    }

    async fn applied(&self) -> Vec<i64> {
        self.client
            .query("SELECT version FROM _sqlx_migrations ORDER BY 1", &[])
            .await
            .unwrap()
            .iter()
            .map(|row| row.get(0))
            .collect()
    }

    async fn drop(self) {
        let Self { name, client } = self;
        drop(client);
        admin()
            .await
            .batch_execute(&format!("DROP DATABASE {name} WITH (FORCE)"))
            .await
            .unwrap();
    }
}

fn all_versions() -> Vec<i64> {
    migrations::migrator().iter().map(|m| m.version).collect()
}

#[tokio::test]
async fn creates_the_schema_once() {
    let db = EmptyDb::new("empty").await;

    db.migrate().await.unwrap();
    db.migrate().await.unwrap();

    assert_eq!(db.applied().await, all_versions());
    db.client
        .query("SELECT id FROM core_recipe", &[])
        .await
        .unwrap();
    db.drop().await;
}

#[tokio::test]
async fn adopts_a_database_django_created() {
    let db = EmptyDb::from_django("django", "0142_remove_read_membership_level").await;

    // Running the baseline here would fail, as its tables already exist.
    db.migrate().await.unwrap();
    db.migrate().await.unwrap();

    assert_eq!(db.applied().await, all_versions());
    db.drop().await;
}

#[tokio::test]
async fn widens_session_key_without_breaking_existing_sessions() {
    let db = EmptyDb::from_django("sessions", "0142_remove_read_membership_level").await;
    db.client
        .execute(
            "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity)
             VALUES ('rawsessionkey123', '', now() + interval '1 day', now())",
            &[],
        )
        .await
        .unwrap();

    db.migrate().await.unwrap();

    let row = db
        .client
        .query_one("SELECT session_key FROM user_sessions_session", &[])
        .await
        .unwrap();
    let stored: String = row.get(0);
    assert_eq!(stored, "rawsessionkey123");

    let hashed = crate::common::sha256_hex("newsessionkey456");
    db.client
        .execute(
            "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity)
             VALUES ($1, '', now() + interval '1 day', now())",
            &[&hashed],
        )
        .await
        .unwrap();
    db.drop().await;
}

#[tokio::test]
async fn refuses_a_database_missing_django_migrations() {
    let db = EmptyDb::from_django("outdated", "0141_something_older").await;

    let err = db.migrate().await.unwrap_err();

    assert!(err.to_string().contains("missing some of Django's"));
    db.drop().await;
}

#[tokio::test]
async fn allows_migrations_from_a_newer_version() {
    let db = EmptyDb::new("rollback").await;
    db.migrate().await.unwrap();
    db.client
        .batch_execute(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (99999999, 'from a newer version', true, '', 0)",
        )
        .await
        .unwrap();

    db.migrate().await.unwrap();
    db.drop().await;
}
