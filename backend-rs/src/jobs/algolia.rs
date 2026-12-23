//! Writes to Algolia's search index, using its REST API.

use std::time::Duration;

use anyhow::{Context, bail};
use serde_json::{Value, json};

const INDEX: &str = "recipes";
/// What Algolia's own clients use.
const BATCH_SIZE: usize = 1000;

pub struct Algolia {
    http: reqwest::Client,
    /// Tried in order until one works.
    base_urls: Vec<String>,
    application_id: String,
    admin_api_key: String,
}

impl Algolia {
    pub fn new(application_id: &str, admin_api_key: &str) -> anyhow::Result<Self> {
        // The order is from Algolia's docs, which say to use the
        // `algolianet.com` hosts when the first one is down.
        let base_urls = [
            format!("https://{application_id}.algolia.net"),
            format!("https://{application_id}-1.algolianet.com"),
            format!("https://{application_id}-2.algolianet.com"),
            format!("https://{application_id}-3.algolianet.com"),
        ];
        Self::with_base_urls(application_id, admin_api_key, base_urls.into())
    }

    /// `base_urls` is for a fake Algolia, in tests.
    pub fn with_base_urls(
        application_id: &str,
        admin_api_key: &str,
        base_urls: Vec<String>,
    ) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()?,
            base_urls,
            application_id: application_id.to_owned(),
            admin_api_key: admin_api_key.to_owned(),
        })
    }

    /// Adds or replaces `recipes`, which need an `objectID`, then deletes the
    /// ones in `deleted_ids`.
    pub async fn update(&self, recipes: Vec<Value>, deleted_ids: &[i32]) -> anyhow::Result<()> {
        let saves = recipes
            .into_iter()
            .map(|recipe| json!({"action": "addObject", "body": recipe}));
        let deletes = deleted_ids
            .iter()
            .map(|id| json!({"action": "deleteObject", "body": {"objectID": id.to_string()}}));
        let requests: Vec<Value> = saves.chain(deletes).collect();
        for batch in requests.chunks(BATCH_SIZE) {
            self.send(&json!({"requests": batch})).await?;
        }
        Ok(())
    }

    async fn send(&self, body: &Value) -> anyhow::Result<()> {
        let mut error = None;
        for base_url in &self.base_urls {
            let result = self
                .http
                .post(format!("{base_url}/1/indexes/{INDEX}/batch"))
                .header("x-algolia-application-id", &self.application_id)
                .header("x-algolia-api-key", &self.admin_api_key)
                .json(body)
                .send()
                .await;
            let failure = match result {
                Ok(response) if response.status().is_success() => return Ok(()),
                Ok(response) => {
                    let status = response.status();
                    let body = response.text().await.unwrap_or_default();
                    if status.is_client_error() {
                        bail!("algolia responded with {status}: {body}");
                    }
                    anyhow::anyhow!("algolia responded with {status}: {body}")
                }
                Err(err) => err.into(),
            };
            tracing::warn!(error = %failure, base_url, "algolia request failed");
            error = Some(failure);
        }
        Err(error.context("no algolia hosts")?)
    }
}
