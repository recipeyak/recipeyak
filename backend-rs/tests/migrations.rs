mod common;

use common::{admin, connect, url};
use recipeyak::migrations;
use tokio_postgres::Client;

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
