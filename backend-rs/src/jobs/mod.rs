//! Background jobs, run by the systemd services in `infra/systemd-services/`.

pub mod algolia;
pub mod image_placeholders;
pub mod search_sync;

use std::time::Instant;

use anyhow::Context;
use sentry::protocol::{Envelope, MonitorCheckIn, MonitorCheckInStatus, MonitorConfig};
use sentry::types::random_uuid;
use tokio_postgres::{Client, NoTls};

pub async fn connect(database_url: &str) -> anyhow::Result<Client> {
    let (client, connection) = tokio_postgres::connect(database_url, NoTls)
        .await
        .context("connecting to postgres")?;
    tokio::spawn(async move {
        if let Err(err) = connection.await {
            tracing::error!(error = %err, "lost the connection to postgres");
        }
    });
    Ok(client)
}

/// Deletes cook checklists nobody has touched for a day.
pub async fn remove_old_checklists(client: &Client) -> anyhow::Result<()> {
    let deleted = cornucopia::queries::jobs::delete_old_cook_checklists()
        .bind(client)
        .await?;
    tracing::info!(deleted, "deleted old checklists");
    Ok(())
}

/// Tells the Sentry cron monitor how the job went. Sentry alerts us when a job
/// fails or doesn't run. The check-ins create the monitor if it doesn't exist.
pub async fn monitored(
    monitor_slug: &str,
    config: MonitorConfig,
    job: impl Future<Output = anyhow::Result<()>>,
) -> anyhow::Result<()> {
    let check_in_id = random_uuid();
    let check_in = |status, duration| {
        let Some(client) = sentry::Hub::current().client() else {
            return;
        };
        let mut envelope = Envelope::new();
        envelope.add_item(MonitorCheckIn {
            check_in_id,
            monitor_slug: monitor_slug.to_owned(),
            status,
            environment: client.options().environment.as_deref().map(str::to_owned),
            duration,
            monitor_config: Some(config.clone()),
        });
        client.send_envelope(envelope);
    };
    let start = Instant::now();
    check_in(MonitorCheckInStatus::InProgress, None);
    let result = job.await;
    let status = match result {
        Ok(()) => MonitorCheckInStatus::Ok,
        Err(_) => MonitorCheckInStatus::Error,
    };
    check_in(status, Some(start.elapsed().as_secs_f64()));
    result
}
