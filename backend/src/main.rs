use std::env;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use clap::{Parser, Subcommand};
use deadpool_postgres::{Manager, ManagerConfig, Pool, RecyclingMethod, Runtime};
use recipeyak::config::Config;
use recipeyak::db::DbPool;
use recipeyak::email::Mailer;
use recipeyak::jobs::algolia::Algolia;
use recipeyak::jobs::{self, image_placeholders, monitored, search_sync};
use recipeyak::{AppState, app, migrations, openapi};
use sentry::protocol::{MonitorConfig, MonitorIntervalUnit, MonitorSchedule};
use tokio::signal::unix::{SignalKind, signal};
use tokio_postgres::NoTls;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::prelude::*;

fn main() -> ExitCode {
    match Cli::parse().command.unwrap_or(Command::Serve) {
        Command::Serve => run(serve()),
        Command::Migrate => return run(job(migrate())),
        Command::RemoveOldChecklists => return run(job(remove_old_checklists())),
        Command::BackfillImagePlaceholders => return run(job(backfill_image_placeholders())),
        Command::SyncSearch { all } => return run(job(sync_search(all))),
        Command::Schema => println!("{}", openapi().to_pretty_json().unwrap()),
        Command::SentryTest => {
            let _guard = init_sentry().expect("RECIPEYAK_RS_SENTRY_DSN must be set");
            panic!("Everything is on fire!");
        }
    }
    ExitCode::SUCCESS
}

fn run<T>(command: impl Future<Output = T>) -> T {
    let _guard = init_sentry();
    init_tracing();
    // Sentry has to be initialized before the runtime starts so its
    // threads inherit the hub, which rules out `#[tokio::main]`.
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(command)
}

/// The guard flushes pending events when dropped, so it must outlive the app.
fn init_sentry() -> Option<sentry::ClientInitGuard> {
    // Skip init entirely when unset, otherwise the SDK falls back to
    // SENTRY_DSN, which is for the server's backups.
    let dsn = env::var("RECIPEYAK_RS_SENTRY_DSN").ok()?;
    let mut options = sentry::ClientOptions::new()
        .send_default_pii(true)
        .traces_sample_rate(1.0);
    options.release = env::var("RECIPEYAK_RS_SENTRY_RELEASE").ok().map(Into::into);
    options.environment = env::var("RECIPEYAK_RS_SENTRY_ENVIRONMENT")
        .ok()
        .map(Into::into);
    Some(sentry::init((dsn, options)))
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Run the HTTP server (default)
    Serve,
    /// Apply the database migrations that haven't been yet
    Migrate,
    /// Print the OpenAPI schema used to generate the UI's API client
    Schema,
    /// Panic to check that errors reach Sentry
    SentryTest,
    /// Delete cook checklists nobody has touched for a day
    RemoveOldChecklists,
    /// Make the blurred previews shown while images load
    BackfillImagePlaceholders,
    /// Send Algolia recipes as they change
    SyncSearch {
        /// Send every recipe once, then exit
        #[arg(long)]
        all: bool,
    },
}

fn init_tracing() {
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_env("RECIPEYAK_RS_LOG").unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .with(
            sentry::integrations::tracing::layer().span_filter(|metadata| {
                // TraceLayer's request span lives until the response body is
                // done, after the Sentry transaction is sent, so it'd never arrive
                // and spans under it would be orphaned. The transaction already
                // covers the request.
                sentry::integrations::tracing::default_span_filter(metadata)
                    && !(metadata.target() == "recipeyak" && metadata.name() == "request")
            }),
        )
        .init();
}

/// `docker stop` sends SIGTERM and systemd sends SIGINT. PID 1 ignores both
/// unless they're handled, so without this we'd be killed after a timeout.
async fn shutdown_signal() {
    let mut sigterm = signal(SignalKind::terminate()).unwrap();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = sigterm.recv() => {}
    }
}

async fn job(job: impl Future<Output = anyhow::Result<()>>) -> ExitCode {
    let result = tokio::select! {
        result = job => result,
        () = shutdown_signal() => {
            tracing::info!("interrupted");
            Ok(())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = format!("{err:#}"), "job failed");
            ExitCode::FAILURE
        }
    }
}

/// How often the timers in `infra/systemd-services/` run a job, for Sentry.
fn every(
    value: u64,
    unit: MonitorIntervalUnit,
    checkin_margin: u64,
    max_runtime: u64,
) -> MonitorConfig {
    MonitorConfig {
        schedule: MonitorSchedule::Interval { value, unit },
        checkin_margin: Some(checkin_margin),
        max_runtime: Some(max_runtime),
        timezone: None,
        failure_issue_threshold: None,
        recovery_threshold: None,
    }
}

async fn migrate() -> anyhow::Result<()> {
    // Not from `Config` so it works without the server's other settings.
    let database_url =
        env::var("RECIPEYAK_RS_DATABASE_URL").context("RECIPEYAK_RS_DATABASE_URL must be set")?;
    migrations::run(&database_url).await
}

async fn remove_old_checklists() -> anyhow::Result<()> {
    let config = Config::from_env();
    let schedule = every(1, MonitorIntervalUnit::Hour, 60, 10);
    monitored("remove-old-cook-checklists", schedule, async {
        let client = jobs::connect(&config.database_url).await?;
        jobs::remove_old_checklists(&client).await
    })
    .await
}

async fn backfill_image_placeholders() -> anyhow::Result<()> {
    let config = Config::from_env();
    let schedule = every(1, MonitorIntervalUnit::Minute, 5, 10);
    monitored("backfill-image-placeholders", schedule, async {
        let client = jobs::connect(&config.database_url).await?;
        image_placeholders::backfill(&client, &config.storage_url).await
    })
    .await
}

async fn sync_search(all: bool) -> anyhow::Result<()> {
    let config = Config::from_env();
    if !all {
        return search_sync::watch(&config.database_url, &algolia(&config)?).await;
    }
    // Allow runs to be 12 hours late: rebooting restarts the timer's 12-hour
    // countdown, and that shouldn't alert.
    let schedule = every(12, MonitorIntervalUnit::Hour, 12 * 60, 10);
    monitored("sync-search-all", schedule, async {
        let algolia = algolia(&config)?;
        let client = jobs::connect(&config.database_url).await?;
        search_sync::sync(&client, &algolia, true).await
    })
    .await
}

fn algolia(config: &Config) -> anyhow::Result<Algolia> {
    // Not in `Config` as the server doesn't need it.
    let admin_api_key = env::var("RECIPEYAK_RS_ALGOLIA_ADMIN_API_KEY")
        .context("RECIPEYAK_RS_ALGOLIA_ADMIN_API_KEY must be set")?;
    Algolia::new(&config.algolia_application_id, &admin_api_key)
}

async fn serve() {
    let config = Config::from_env();
    let pg_config = config
        .database_url
        .parse()
        .expect("invalid RECIPEYAK_RS_DATABASE_URL");
    // Postgres runs on the same host without SSL.
    let manager = Manager::from_config(
        pg_config,
        NoTls,
        ManagerConfig {
            recycling_method: RecyclingMethod::Fast,
        },
    );
    // Connections are opened on first use, like sqlx's `connect_lazy`. The
    // timeouts match sqlx's default `acquire_timeout`; deadpool has none.
    let timeout = Some(Duration::from_secs(30));
    let pool = Pool::builder(manager)
        .max_size(30)
        .runtime(Runtime::Tokio1)
        .wait_timeout(timeout)
        .create_timeout(timeout)
        .recycle_timeout(timeout)
        .build()
        .unwrap();
    let addr = format!("0.0.0.0:{}", config.port);
    let mailer = Mailer::new(config.smtp.as_ref()).expect("invalid RECIPEYAK_RS_EMAIL_HOST");
    let state = AppState {
        pool: DbPool::new(pool),
        config: Arc::new(config),
        http: reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap(),
        mailer,
    };

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on {addr}");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();
}
