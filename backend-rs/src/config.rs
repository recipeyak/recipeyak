use std::env;

use url::Url;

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
    /// Signs sessions and password reset tokens.
    pub secret_key: String,
    /// Whether the session cookie is HTTPS only.
    pub secure_cookies: bool,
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

/// The secret key when `DEBUG` is set.
pub const DEV_SECRET_KEY: &str = "+p(5+wb+(l2$@iv!1*3=5xnrw2gvi+l$kuo9s7=u6*)ri4v6as";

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
            secret_key: if debug {
                DEV_SECRET_KEY.into()
            } else {
                required("RECIPEYAK_RS_DJANGO_SECRET_KEY")
            },
            secure_cookies: !debug,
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

fn required(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| panic!("{name} must be set"))
}
