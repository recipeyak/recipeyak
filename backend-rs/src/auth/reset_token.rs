//! `django.contrib.auth.tokens.PasswordResetTokenGenerator`
//!
//! A token signs the user's password hash and last login, so using it or
//! logging in invalidates it.

use aws_lc_rs::constant_time::verify_slices_are_equal;
use chrono::{DateTime, Utc};
use cornucopia::queries::auth::UserCredentials;

use super::{hex, salted_hmac};

const KEY_SALT: &str = "django.contrib.auth.tokens.PasswordResetTokenGenerator";
/// Tokens count seconds from 2001-01-01.
const EPOCH: i64 = 978_307_200;
/// `PASSWORD_RESET_TIMEOUT`, 3 days.
const TIMEOUT: i64 = 60 * 60 * 24 * 3;

pub fn make_token(user: &UserCredentials, secret_key: &str, now: DateTime<Utc>) -> String {
    token_at(user, secret_key, now.timestamp() - EPOCH)
}

pub fn check_token(
    user: &UserCredentials,
    secret_key: &str,
    token: &str,
    now: DateTime<Utc>,
) -> bool {
    let Some((timestamp, _)) = token.split_once('-') else {
        return false;
    };
    let Ok(timestamp) = i64::from_str_radix(timestamp, 36) else {
        return false;
    };
    let expected = token_at(user, secret_key, timestamp);
    verify_slices_are_equal(expected.as_bytes(), token.as_bytes()).is_ok()
        && now.timestamp() - EPOCH - timestamp <= TIMEOUT
}

/// `_make_token_with_timestamp`
fn token_at(user: &UserCredentials, secret_key: &str, timestamp: i64) -> String {
    let last_login = user
        .last_login
        .map(|at| at.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default();
    let value = format!(
        "{}{}{last_login}{timestamp}{}",
        user.id, user.password, user.email
    );
    let signature = hex(&salted_hmac(KEY_SALT, &value, secret_key));
    // Django keeps every other character to shorten the URL.
    let signature: String = signature.chars().step_by(2).collect();
    format!("{}-{signature}", base36(timestamp))
}

fn base36(mut value: i64) -> String {
    let mut digits = Vec::new();
    while value > 0 {
        let digit = u32::try_from(value % 36).expect("a remainder is in range");
        digits.push(char::from_digit(digit, 36).expect("a remainder is a digit"));
        value /= 36;
    }
    digits.into_iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET_KEY: &str = crate::config::DEV_SECRET_KEY;

    fn user(last_login: Option<&str>) -> UserCredentials {
        UserCredentials {
            id: 42,
            email: "Alice@example.com".into(),
            password: "pbkdf2_sha256$1$salt$hash".into(),
            last_login: last_login.map(|at| at.parse().unwrap()),
        }
    }

    fn at(timestamp: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(EPOCH + timestamp, 0).unwrap()
    }

    #[test]
    fn makes_the_same_tokens_as_django() {
        for (last_login, expected) in [
            (None, "d8ary8-336e45cb8ac8df17f5d18a1b11de383b"),
            (
                Some("2026-12-01T09:05:03.123456Z"),
                "d8ary8-70d74dd54dbd3503114c76f04215f078",
            ),
        ] {
            let token = make_token(&user(last_login), SECRET_KEY, at(800_000_000));
            assert_eq!(token, expected);
        }
    }

    #[test]
    fn tokens_expire_and_are_for_one_login() {
        let user = user(None);
        let token = make_token(&user, SECRET_KEY, at(800_000_000));
        let check = |user, token: &str, now| check_token(user, SECRET_KEY, token, at(now));

        assert!(check(&user, &token, 800_000_000 + TIMEOUT));
        assert!(!check(&user, &token, 800_000_001 + TIMEOUT));
        let logged_in = self::user(Some("2026-12-01T09:05:03Z"));
        assert!(!check(&logged_in, &token, 800_000_000));
        for token in [
            "",
            "-",
            "d8ary8",
            "d8ary8-",
            "d8ary9-336e45cb8ac8df17f5d18a1b11de383b",
        ] {
            assert!(!check(&user, token, 800_000_000), "{token}");
        }
    }
}
