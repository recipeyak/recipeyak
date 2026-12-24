use std::env;

use url::Url;
use webauthn_rs::prelude::{Webauthn, WebauthnBuilder};

use crate::storage::S3;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    /// `https://{RECIPEYAK_RS_STORAGE_HOSTNAME}`, the base for upload URLs.
    pub storage_url: Url,
    /// `RECIPEYAK_RS_STORAGE_BUCKET_NAME` and the AWS credentials for it.
    pub s3: S3,
    pub port: u16,
    /// Realtime updates aren't published when unset.
    pub ably_api_key: Option<String>,
    /// Ably's REST API, pointed at a fake in tests.
    pub ably_url: Url,
    pub algolia_application_id: String,
    /// The search-only key, which the secured keys given to the UI are
    /// derived from.
    pub algolia_search_api_key: String,
    /// The image CDN's crop parameters for link preview images.
    pub image_transform: ImageTransform,
    /// Whether the session cookie is HTTPS only.
    pub secure_cookies: bool,
    pub webauthn: Webauthn,
    /// Emails are logged when unset.
    pub smtp: Option<Smtp>,
    /// Signing up fails when unset.
    pub turnstile_secret_key: Option<String>,
    /// Cloudflare's siteverify API, pointed at a fake in tests.
    pub turnstile_url: Url,
    /// Lets recipes be imported from private addresses. Only for tests, as it
    /// lets users reach our internal services.
    pub scrape_private_addresses: bool,
}

#[derive(Clone, Debug)]
pub struct Smtp {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
}

#[derive(Clone, Copy, Debug)]
pub enum ImageTransform {
    Imgix,
    Twicpics,
}

impl Config {
    pub fn from_env() -> Self {
        let debug = env::var("RECIPEYAK_RS_DEBUG").as_deref() == Ok("1");
        Self {
            database_url: required("RECIPEYAK_RS_DATABASE_URL"),
            storage_url: env::var("RECIPEYAK_RS_STORAGE_URL")
                .ok()
                .filter(|url| !url.is_empty())
                .unwrap_or_else(|| format!("https://{}", required("RECIPEYAK_RS_STORAGE_HOSTNAME")))
                .parse()
                .expect("invalid RECIPEYAK_RS_STORAGE_URL or RECIPEYAK_RS_STORAGE_HOSTNAME"),
            s3: S3::new(
                required("RECIPEYAK_RS_STORAGE_BUCKET_NAME"),
                &required("RECIPEYAK_RS_AWS_ACCESS_KEY_ID"),
                &required("RECIPEYAK_RS_AWS_SECRET_ACCESS_KEY"),
                env::var("RECIPEYAK_RS_AWS_ENDPOINT_URL")
                    .ok()
                    .filter(|url| !url.is_empty()),
            ),
            port: env::var("RECIPEYAK_RS_PORT")
                .ok()
                .and_then(|p| p.parse().ok())
                .unwrap_or(8001),
            ably_api_key: env::var("RECIPEYAK_RS_ABLY_API_KEY")
                .ok()
                .filter(|key| !key.is_empty()),
            ably_url: Url::parse("https://rest.ably.io").unwrap(),
            algolia_application_id: required("RECIPEYAK_RS_ALGOLIA_APPLICATION_ID"),
            algolia_search_api_key: required("RECIPEYAK_RS_ALGOLIA_SEARCH_ONLY_API_KEY"),
            image_transform: match env::var("RECIPEYAK_RS_IMAGE_TRANSFORM_FORMAT").as_deref() {
                Ok("imgix") => ImageTransform::Imgix,
                Ok("twicpics") | Err(_) => ImageTransform::Twicpics,
                Ok(other) => panic!("unexpected RECIPEYAK_RS_IMAGE_TRANSFORM_FORMAT {other:?}"),
            },
            secure_cookies: !debug,
            webauthn: if debug {
                local_webauthn()
            } else {
                production_webauthn()
            },
            smtp: (!debug).then(|| Smtp {
                host: required("RECIPEYAK_RS_EMAIL_HOST"),
                port: env::var("RECIPEYAK_RS_EMAIL_PORT").map_or(587, |port| {
                    port.parse().expect("invalid RECIPEYAK_RS_EMAIL_PORT")
                }),
                user: required("RECIPEYAK_RS_EMAIL_HOST_USER"),
                password: required("RECIPEYAK_RS_EMAIL_HOST_PASSWORD"),
            }),
            turnstile_secret_key: env::var("RECIPEYAK_RS_TURNSTILE_SECRET_KEY")
                .ok()
                .filter(|key| !key.is_empty()),
            turnstile_url: Url::parse("https://challenges.cloudflare.com/turnstile/v0/siteverify")
                .unwrap(),
            scrape_private_addresses: false,
        }
    }
}

pub fn production_webauthn() -> Webauthn {
    let origin = Url::parse("https://recipeyak.com").unwrap();
    WebauthnBuilder::new("recipeyak.com", &origin)
        .unwrap()
        .append_allowed_origin(&Url::parse("https://www.recipeyak.com").unwrap())
        .rp_name("RecipeYak")
        .build()
        .unwrap()
}

fn local_webauthn() -> Webauthn {
    let origin = Url::parse("http://localhost:5173").unwrap();
    WebauthnBuilder::new("localhost", &origin)
        .unwrap()
        .allow_any_port(true)
        .rp_name("RecipeYak")
        .build()
        .unwrap()
}

fn required(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} must be set"))
}
