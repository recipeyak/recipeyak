//! Logging in and out. Requests are authenticated by the session row's user
//! id, see `extract::user`.

use std::convert::Infallible;
use std::fmt::Write as _;
use std::net::IpAddr;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, header};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use cornucopia::client::{GenericClient, Params as _};
use cornucopia::queries::session::{
    DeleteSessionByKeyParams, InsertSessionParams, delete_session_by_key, insert_session,
};
use sha2::{Digest, Sha256};

use crate::config::Config;
use crate::error::ApiError;
use crate::random::random_string;

pub const COOKIE_NAME: &str = "sessionid";
const AGE_DAYS: i32 = 365;

pub fn hash_session_key(session_key: &str) -> String {
    let digest = Sha256::digest(session_key.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// The session and device a request came from.
pub struct Client {
    jar: CookieJar,
    ip: Option<IpAddr>,
    user_agent: Option<String>,
}

impl<S: Send + Sync> FromRequestParts<S> for Client {
    type Rejection = Infallible;

    async fn from_request_parts(parts: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        Ok(Self {
            jar: CookieJar::from_headers(&parts.headers),
            ip: client_ip(&parts.headers),
            user_agent: parts
                .headers
                .get(header::USER_AGENT)
                // The column's `max_length`.
                .map(|agent| {
                    String::from_utf8_lossy(agent.as_bytes())
                        .chars()
                        .take(200)
                        .collect()
                }),
        })
    }
}

/// `XForwardedForMiddleware`. nginx sets the header to the visitor's IP.
fn client_ip(headers: &HeaderMap) -> Option<IpAddr> {
    let forwarded = headers.get("x-forwarded-for")?.to_str().ok()?;
    forwarded.split(',').next()?.trim().parse().ok()
}

impl Client {
    pub fn ip(&self) -> Option<IpAddr> {
        self.ip
    }

    pub fn session_key(&self) -> Option<&str> {
        self.jar.get(COOKIE_NAME).map(|cookie| cookie.value())
    }

    pub fn into_jar(self) -> CookieJar {
        self.jar
    }

    pub async fn log_in(
        self,
        db: &impl GenericClient,
        config: &Config,
        user_id: i32,
    ) -> Result<CookieJar, ApiError> {
        self.delete_session(db).await?;
        let session_key = random_string(32);
        let session_key_hash = hash_session_key(&session_key);
        insert_session()
            .params(
                db,
                &InsertSessionParams {
                    session_key: &session_key_hash,
                    age_days: AGE_DAYS,
                    user_agent: self.user_agent,
                    ip: self.ip.map(|ip| ip.to_string()),
                    user_id,
                },
            )
            .await?;
        let cookie = Cookie::build((COOKIE_NAME, session_key))
            .path("/")
            .max_age(time::Duration::days(AGE_DAYS.into()))
            .http_only(true)
            .same_site(SameSite::Lax)
            .secure(config.secure_cookies);
        Ok(self.jar.add(cookie))
    }

    pub async fn log_out(self, db: &impl GenericClient) -> Result<CookieJar, ApiError> {
        self.delete_session(db).await?;
        Ok(self.clear_cookie())
    }

    pub fn clear_cookie(self) -> CookieJar {
        self.jar.remove(Cookie::build(COOKIE_NAME).path("/"))
    }

    async fn delete_session(&self, db: &impl GenericClient) -> Result<(), ApiError> {
        if let Some(cookie) = self.jar.get(COOKIE_NAME) {
            let session_key = cookie.value();
            let session_key_hash = hash_session_key(session_key);
            delete_session_by_key()
                .params(
                    db,
                    &DeleteSessionByKeyParams {
                        session_key_hash: &session_key_hash,
                        session_key,
                    },
                )
                .await?;
        }
        Ok(())
    }
}
