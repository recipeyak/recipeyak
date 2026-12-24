//! Applies the SQL files in `migrations/`, which are built into the binary.

use anyhow::{Context, bail};
use sqlx::migrate::Migrator;
use sqlx::{Connection, PgConnection};

pub fn migrator() -> Migrator {
    let mut migrator = sqlx::migrate!();
    // Lets a rollback deploy a version from before the latest migration.
    migrator.set_ignore_missing(true);
    migrator
}

/// Production's schema when these replaced Django's migrations.
const BASELINE: i64 = 1;

pub async fn run(database_url: &str) -> anyhow::Result<()> {
    let mut conn = PgConnection::connect(database_url)
        .await
        .context("connecting to the database")?;
    adopt_django_database(&mut conn).await?;
    migrator()
        .run(&mut conn)
        .await
        .context("applying migrations")?;
    conn.close().await?;
    tracing::info!("migrations are up to date");
    Ok(())
}

/// Record the baseline as applied, without running it, on databases that
/// Django's migrations created. Production has done this, but people's local
/// databases may not have.
async fn adopt_django_database(conn: &mut PgConnection) -> anyhow::Result<()> {
    let has_django: bool =
        sqlx::query_scalar("SELECT to_regclass('django_migrations') IS NOT NULL")
            .fetch_one(&mut *conn)
            .await?;
    if !has_django {
        return Ok(());
    }
    // Null when the table is empty, which is how the baseline creates it.
    let up_to_date: Option<bool> = sqlx::query_scalar(
        "SELECT bool_or(app = 'recipeyak' AND name = '0142_remove_read_membership_level')
         FROM django_migrations",
    )
    .fetch_one(&mut *conn)
    .await?;
    match up_to_date {
        None => Ok(()),
        Some(true) => migrator()
            .skip(&mut *conn, Some(BASELINE))
            .await
            .context("adopting the database from Django"),
        Some(false) => bail!(
            "this database is missing some of Django's migrations. Run `manage.py migrate` \
             from commit 6ebedf79 first, or start with an empty database"
        ),
    }
}
