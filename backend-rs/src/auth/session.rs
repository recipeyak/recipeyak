//! `django.contrib.auth.login` and `logout`, with the session stored by
//! `user_sessions`.
//!
//! Requests here are authenticated by the session row's user id, see
//! `extract::user`. Django reads the signed `session_data` instead.

use std::convert::Infallible;
use std::net::IpAddr;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, header};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::Utc;
use cornucopia::client::{GenericClient, Params as _};
use cornucopia::queries::session::{InsertSessionParams, delete_session_by_key, insert_session};
use rand::RngExt;
use serde::Serialize;

use super::{hex, salted_hmac};
use crate::config::Config;
use crate::error::ApiError;

pub const COOKIE_NAME: &str = "sessionid";
/// `SESSION_COOKIE_AGE`
const AGE_DAYS: i32 = 365;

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

    /// Replaces the request's session, if it has one, with a new one for the
    /// user. Returns the cookie to respond with, once `db` is committed.
    ///
    /// Django keeps the session when the user is already logged in to it.
    pub async fn log_in(
        self,
        db: &impl GenericClient,
        config: &Config,
        user_id: i32,
        password_hash: &str,
    ) -> Result<CookieJar, ApiError> {
        self.delete_session(db).await?;
        let session_key = new_session_key();
        insert_session()
            .params(
                db,
                &InsertSessionParams {
                    session_key: &session_key,
                    session_data: session_data(
                        &config.secret_key,
                        user_id,
                        password_hash,
                        Utc::now().timestamp(),
                    ),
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

    /// `log_out`, for when the session is already deleted.
    pub fn clear_cookie(self) -> CookieJar {
        self.jar.remove(Cookie::build(COOKIE_NAME).path("/"))
    }

    async fn delete_session(&self, db: &impl GenericClient) -> Result<(), ApiError> {
        if let Some(cookie) = self.jar.get(COOKIE_NAME) {
            delete_session_by_key().bind(db, &cookie.value()).await?;
        }
        Ok(())
    }
}

/// `SessionBase._get_new_session_key`
fn new_session_key() -> String {
    const CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    let mut rng = rand::rng();
    (0..32)
        .map(|_| char::from(CHARS[rng.random_range(0..CHARS.len())]))
        .collect()
}

#[derive(Serialize)]
struct SessionData {
    #[serde(rename = "_auth_user_id")]
    user_id: String,
    #[serde(rename = "_auth_user_backend")]
    backend: &'static str,
    #[serde(rename = "_auth_user_hash")]
    auth_hash: String,
}

/// `SessionBase.encode`, which is `signing.dumps`. Django compresses the JSON
/// when that's shorter, but reads it either way.
fn session_data(secret_key: &str, user_id: i32, password_hash: &str, timestamp: i64) -> String {
    let auth_hash = hex(&salted_hmac(
        "django.contrib.auth.models.AbstractBaseUser.get_session_auth_hash",
        password_hash,
        secret_key,
    ));
    let session = SessionData {
        user_id: user_id.to_string(),
        backend: "django.contrib.auth.backends.ModelBackend",
        auth_hash,
    };
    let session = serde_json::to_string(&session).expect("strings serialize");
    let value = format!("{}:{}", URL_SAFE_NO_PAD.encode(session), base62(timestamp));
    let signature = salted_hmac(
        "django.contrib.sessions.SessionStoresigner",
        &value,
        secret_key,
    );
    format!("{value}:{}", URL_SAFE_NO_PAD.encode(signature))
}

/// `django.core.signing.b62_encode`
fn base62(mut value: i64) -> String {
    const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let mut digits = Vec::new();
    while value > 0 {
        let digit = usize::try_from(value % 62).expect("a remainder is in range");
        digits.push(char::from(DIGITS[digit]));
        value /= 62;
    }
    digits.into_iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_session_data_like_django() {
        // `signing.dumps` for the user in `reset_token`'s tests.
        let expected = "eyJfYXV0aF91c2VyX2lkIjoiNDIiLCJfYXV0aF91c2VyX2JhY2tlbmQiOiJkamFuZ28uY29udHJpYi5hdXRoLmJhY2tlbmRzLk1vZGVsQmFja2VuZCIsIl9hdXRoX3VzZXJfaGFzaCI6IjdkNDhlMzI4ZDE4NWRkMDI2ZmFmODJiMzgyOWZlMDNhZmFhMGJkNTIxMmNiOTQzMzIwNWU3MGE0OGU1YTBkYTQifQ:1xocE4:ImjfH1xD38sEEZZyR81LXmAhFsG0LCyTdjFFGbHk9iE";

        let actual = session_data(
            crate::config::DEV_SECRET_KEY,
            42,
            "pbkdf2_sha256$1$salt$hash",
            1_800_000_000,
        );

        assert_eq!(actual, expected);
    }
}
