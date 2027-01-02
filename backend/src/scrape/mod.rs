//! Imports a recipe from another site. Port of `recipeyak.scraper`.

mod duration;
pub mod extract;
pub mod fetch;
mod schema_org;

use std::time::{Duration, Instant};

use futures_util::future::join_all;
use url::Url;

use extract::{ExtractedRecipe, extract_recipe};
use fetch::{Body, FetchError, Fetcher};

// These add up to less than the 30 seconds a request can take.
const PAGE_TIMEOUT: Duration = Duration::from_secs(10);
const IMAGE_SIZE_TIMEOUT: Duration = Duration::from_secs(3);
const IMAGE_TIMEOUT: Duration = Duration::from_secs(8);
/// Sites list the same image at several sizes.
const MAX_IMAGES: usize = 6;

pub struct Scraper {
    fetcher: Fetcher,
    started: Instant,
}

pub struct Page {
    pub url: String,
    pub html: String,
    pub recipe: ExtractedRecipe,
}

impl Page {
    pub async fn from_html(url: &str, html: String) -> Result<Self, ScrapeError> {
        let url = parse_url(url)
            .filter(|url| matches!(url.scheme(), "http" | "https"))
            .ok_or(ScrapeError::InvalidUrl)?;
        Self::parse(url, html.into_bytes()).await
    }

    async fn parse(url: Url, body: Vec<u8>) -> Result<Self, ScrapeError> {
        // Parsing a large page takes long enough to hold up other requests.
        tokio::task::spawn_blocking(move || {
            // Postgres can't store NUL.
            let html = String::from_utf8_lossy(&body).replace('\0', "");
            let recipe = extract_recipe(&html, &url).ok_or(ScrapeError::NoRecipe)?;
            Ok(Page {
                url: url.into(),
                html,
                recipe,
            })
        })
        .await
        .map_err(|err| ScrapeError::Internal(err.into()))?
    }
}

#[derive(Debug)]
pub enum ScrapeError {
    InvalidUrl,
    NoRecipe,
    Connection(anyhow::Error),
    Internal(anyhow::Error),
}

impl From<FetchError> for ScrapeError {
    fn from(err: FetchError) -> Self {
        match err {
            FetchError::UnacceptableUrl => ScrapeError::InvalidUrl,
            FetchError::Failed(err) => ScrapeError::Connection(err),
        }
    }
}

impl Scraper {
    /// `allow_private` is for tests, whose fake sites are on localhost.
    pub fn new(allow_private: bool) -> anyhow::Result<Self> {
        Ok(Self {
            fetcher: Fetcher::new(allow_private)?,
            started: Instant::now(),
        })
    }

    pub async fn page(&self, url: &str) -> Result<Page, ScrapeError> {
        let url = parse_url(url).ok_or(ScrapeError::InvalidUrl)?;
        let body = self.fetcher.get(&url, PAGE_TIMEOUT).await?;
        Page::parse(url, body.bytes).await
    }

    /// Downloads the largest of the images. A recipe is still worth importing
    /// without one, so failing to only logs.
    pub async fn largest_image(&self, urls: &[Url]) -> Option<(Url, Body)> {
        let urls = &urls[..urls.len().min(MAX_IMAGES)];
        let mut largest = urls.first()?;
        if urls.len() > 1 {
            let sizes = join_all(
                urls.iter()
                    .map(|url| self.fetcher.image_size(url, IMAGE_SIZE_TIMEOUT)),
            )
            .await;
            let mut max = None;
            for (url, size) in urls.iter().zip(sizes) {
                // the first of equals, which is the best guess
                if size > max {
                    max = size;
                    largest = url;
                }
            }
        }
        match self.fetcher.get(largest, IMAGE_TIMEOUT).await {
            Ok(body) if body.content_type.starts_with("image/") => Some((largest.clone(), body)),
            Ok(body) => {
                tracing::info!(url = %largest, content_type = body.content_type, "not an image");
                None
            }
            Err(err) => {
                tracing::warn!(url = %largest, ?err, "could not fetch recipe image");
                None
            }
        }
    }

    pub fn duration_sec(&self) -> i32 {
        self.started
            .elapsed()
            .as_secs()
            .try_into()
            .unwrap_or(i32::MAX)
    }
}

/// People paste links without the `https://`.
fn parse_url(url: &str) -> Option<Url> {
    let has_scheme = url.split(['?', '#']).next()?.contains("://");
    let url = if has_scheme {
        Url::parse(url)
    } else {
        Url::parse(&format!("https://{url}"))
    };
    url.ok()
}
