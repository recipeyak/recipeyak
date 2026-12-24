//! Applies the SQL files in `migrations/`, which are built into the binary.

use anyhow::Context;
use sqlx::migrate::Migrator;
use sqlx::{Connection, PgConnection};

pub fn migrator() -> Migrator {
    let mut migrator = sqlx::migrate!();
    // Lets a rollback deploy a version from before the latest migration.
    migrator.set_ignore_missing(true);
    migrator
}

pub async fn run(database_url: &str) -> anyhow::Result<()> {
    let mut conn = PgConnection::connect(database_url)
        .await
        .context("connecting to the database")?;
    migrator()
        .run(&mut conn)
        .await
        .context("applying migrations")?;
    conn.close().await?;
    tracing::info!("migrations are up to date");
    Ok(())
}
