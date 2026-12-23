//! Port of `recipeyak.turnstile`: Cloudflare's captcha.

use std::net::IpAddr;

use serde::Deserialize;
use serde_json::json;

use crate::AppState;
use crate::error::ApiError;

const HOSTNAME: &str = "recipeyak.com";

#[derive(Deserialize)]
struct Verification {
    success: bool,
    hostname: Option<String>,
    action: Option<String>,
    #[serde(default)]
    metadata: Metadata,
}

#[derive(Default, Deserialize)]
struct Metadata {
    #[serde(default)]
    result_with_testing_key: bool,
}

pub async fn verify_token(
    state: &AppState,
    token: &str,
    action: &str,
    remote_ip: Option<IpAddr>,
) -> Result<bool, ApiError> {
    let secret =
        state.config.turnstile_secret_key.as_ref().ok_or_else(|| {
            ApiError::internal("RECIPEYAK_RS_TURNSTILE_SECRET_KEY is not configured")
        })?;
    let mut body = json!({"secret": secret, "response": token});
    if let Some(ip) = remote_ip {
        body["remoteip"] = json!(ip);
    }
    let verification: Verification = state
        .http
        .post(state.config.turnstile_url.clone())
        .json(&body)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(verification.is_valid(action))
}

impl Verification {
    fn is_valid(&self, action: &str) -> bool {
        // Cloudflare's dev test keys always report hostname example.com and no
        // action. Only test secrets return this, so production can't hit it.
        // Otherwise, reject tokens solved on another site or for a different
        // widget.
        self.success
            && (self.metadata.result_with_testing_key
                || (self.hostname.as_deref() == Some(HOSTNAME)
                    && self.action.as_deref() == Some(action)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_hostname_and_action() {
        for (body, expected) in [
            (
                json!({"success": true, "hostname": "recipeyak.com", "action": "signup"}),
                true,
            ),
            (
                json!({"success": false, "hostname": "recipeyak.com", "action": "signup"}),
                false,
            ),
            (
                json!({"success": true, "hostname": "evil.example", "action": "signup"}),
                false,
            ),
            (
                json!({"success": true, "hostname": "recipeyak.com", "action": "login"}),
                false,
            ),
            (json!({"success": true, "hostname": "recipeyak.com"}), false),
            (
                json!({"success": true, "hostname": "example.com", "metadata": {"result_with_testing_key": true}}),
                true,
            ),
        ] {
            let verification: Verification = serde_json::from_value(body.clone()).unwrap();
            assert_eq!(verification.is_valid("signup"), expected, "{body}");
        }
    }
}
