//! Keeps Algolia's copy of the recipes, which search uses, up to date.
//!
//! Triggers in the database add recipes to `recipe_index_queue` when they, or
//! something shown with them, change, then notify `CHANNEL`.

use std::time::Duration;

use anyhow::{Context, bail};
use cornucopia::client::Params as _;
use cornucopia::queries::jobs::{
    RecipesToIndexParams, delete_from_recipe_index_queue, recipe_index_queue, recipes_to_index,
};
use futures_util::StreamExt;
use futures_util::stream::poll_fn;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::time::sleep;
use tokio_postgres::{AsyncMessage, Client, NoTls};

use super::algolia::Algolia;

const CHANNEL: &str = "recipe_enqueued_for_indexing";
const RETRY_AFTER: Duration = Duration::from_secs(60);

/// Sends Algolia the recipes in the queue, or every recipe when `all` is set.
pub async fn sync(client: &Client, algolia: &Algolia, all: bool) -> anyhow::Result<()> {
    let queue = recipe_index_queue().bind(client).all().await?;
    if queue.is_empty() && !all {
        return Ok(());
    }
    let recipe_ids: Vec<i32> = queue.iter().map(|row| row.recipe_id).collect();
    let recipes = recipes_to_index()
        .params(
            client,
            &RecipesToIndexParams {
                recipe_ids: &recipe_ids,
                all,
            },
        )
        .all()
        .await?
        .iter()
        .map(|recipe| serde_json::from_str(recipe))
        .collect::<Result<Vec<Value>, _>>()?;
    let deleted_ids: Vec<i32> = queue
        .iter()
        .filter(|row| row.deleted)
        .map(|row| row.recipe_id)
        .collect();
    let updated = recipes.len();
    algolia.update(recipes, &deleted_ids).await?;

    // Only the rows from above, as a recipe can change again while we're
    // sending it.
    let ids: Vec<i32> = queue.iter().map(|row| row.id).collect();
    delete_from_recipe_index_queue().bind(client, &ids).await?;
    tracing::info!(updated, deleted = deleted_ids.len(), "synced recipes");
    Ok(())
}

/// Syncs recipes as they change. Only returns if the database connection is
/// lost, for systemd to restart it.
pub async fn watch(database_url: &str, algolia: &Algolia) -> anyhow::Result<()> {
    let (client, mut connection) = tokio_postgres::connect(database_url, NoTls)
        .await
        .context("connecting to postgres")?;
    let (changed, mut changes) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut messages = poll_fn(move |cx| connection.poll_message(cx));
        while let Some(message) = messages.next().await {
            match message {
                Ok(AsyncMessage::Notification(_)) => {
                    let _ = changed.send(());
                }
                Ok(_) => {}
                Err(err) => {
                    tracing::warn!(error = %err, "postgres connection failed");
                    // Polling again can hang forever if a query was running.
                    break;
                }
            }
        }
        // Dropping `changed` ends the loop below.
    });
    // Before the first sync, so changes made during it aren't missed.
    client.batch_execute(&format!("LISTEN {CHANNEL}")).await?;
    tracing::info!("watching for changes");
    loop {
        // One sync covers every change so far.
        while changes.try_recv().is_ok() {}
        let change = match sync(&client, algolia, false).await {
            Ok(()) => changes.recv().await,
            Err(err) => {
                tracing::error!(error = format!("{err:#}"), "failed to sync recipes");
                tokio::select! {
                    change = changes.recv() => change,
                    () = sleep(RETRY_AFTER) => Some(()),
                }
            }
        };
        if change.is_none() {
            bail!("lost the connection to postgres");
        }
    }
}
