//! `django.contrib.auth.hashers`

use std::num::NonZeroU32;

use aws_lc_rs::constant_time::verify_slices_are_equal;
use aws_lc_rs::pbkdf2;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use md5::{Digest, Md5};
use tokio::sync::Semaphore;

use super::hex;
use crate::error::ApiError;
use crate::random::random_string;

/// `PBKDF2PasswordHasher.iterations`. Django raises it every release, and
/// hashes with fewer are upgraded on login.
const ITERATIONS: NonZeroU32 = NonZeroU32::new(1_500_000).unwrap();
/// `BasePasswordHasher.salt`, 128 bits of entropy.
const SALT_LENGTH: usize = 22;

/// `MinimumLengthValidator`
pub const TOO_SHORT: &str = "This password is too short. It must contain at least 8 characters.";

/// Hashing takes a good part of a second of CPU, so limit how much of it
/// logins can take from other requests.
static HASHING: Semaphore = Semaphore::const_new(4);

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Verified {
    Incorrect,
    Correct,
    /// Correct, but hashed with older settings, so should be hashed again.
    Outdated,
}

pub fn is_too_short(password: &str) -> bool {
    password.chars().count() < 8
}

/// `make_password`
pub async fn hash(password: &str) -> Result<String, ApiError> {
    let password = password.to_owned();
    run(move || encode(&password, &random_string(SALT_LENGTH), ITERATIONS)).await
}

/// `verify_password`. Pass `None` when there's no such user, to take as long
/// as when there is.
pub async fn verify(password: &str, encoded: Option<&str>) -> Result<Verified, ApiError> {
    // `is_password_usable`. Users who were invited but haven't signed up have
    // an unusable one.
    let Some(encoded) = encoded.filter(|encoded| !encoded.starts_with('!')) else {
        hash(password).await?;
        return Ok(Verified::Incorrect);
    };
    let (password, encoded) = (password.to_owned(), encoded.to_owned());
    run(move || check(&password, &encoded)).await?
}

async fn run<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> Result<T, ApiError> {
    let _permit = HASHING.acquire().await?;
    Ok(tokio::task::spawn_blocking(work).await?)
}

fn check(password: &str, encoded: &str) -> Result<Verified, ApiError> {
    let unexpected = || ApiError::internal("unexpected password hash format");
    let (algorithm, rest) = encoded.split_once('$').ok_or_else(unexpected)?;
    let (expected, outdated) = match algorithm {
        "pbkdf2_sha256" => {
            let (iterations, rest) = rest.split_once('$').ok_or_else(unexpected)?;
            let (salt, _) = rest.split_once('$').ok_or_else(unexpected)?;
            let iterations = iterations.parse().map_err(|_| unexpected())?;
            (
                encode(password, salt, iterations),
                iterations < ITERATIONS || salt.len() < SALT_LENGTH,
            )
        }
        // Django hashes with this when `DEBUG` is set, so local users have it.
        "md5" => {
            let (salt, _) = rest.split_once('$').ok_or_else(unexpected)?;
            let hash = Md5::new()
                .chain_update(salt)
                .chain_update(password)
                .finalize();
            (format!("md5${salt}${}", hex(&hash)), true)
        }
        _ => return Err(unexpected()),
    };
    Ok(
        match verify_slices_are_equal(expected.as_bytes(), encoded.as_bytes()) {
            Err(_) => Verified::Incorrect,
            Ok(()) if outdated => Verified::Outdated,
            Ok(()) => Verified::Correct,
        },
    )
}

/// `PBKDF2PasswordHasher.encode`
fn encode(password: &str, salt: &str, iterations: NonZeroU32) -> String {
    let mut hash = [0; 32];
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        iterations,
        salt.as_bytes(),
        password.as_bytes(),
        &mut hash,
    );
    format!(
        "pbkdf2_sha256${iterations}${salt}${}",
        STANDARD.encode(hash)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    // Both from Django's hashers.
    const PBKDF2: &str =
        "pbkdf2_sha256$1000$abcdefghijklmnopqrstuv$wloEWyqIQEM306HbKUkSN5F0B1oL6EjEqDMG/nkmdRE=";
    const MD5: &str = "md5$salt$5ab3a21114c70538c5574336e91b9dcd";

    #[test]
    fn encodes_like_django() {
        let iterations = NonZeroU32::new(1000).unwrap();
        assert_eq!(
            encode("pässword123", "abcdefghijklmnopqrstuv", iterations),
            PBKDF2
        );
    }

    #[test]
    fn checks_djangos_hashes() {
        for (password, encoded, expected) in [
            ("pässword123", PBKDF2, Verified::Outdated),
            ("password123", PBKDF2, Verified::Incorrect),
            ("password123", MD5, Verified::Outdated),
            ("password124", MD5, Verified::Incorrect),
        ] {
            assert_eq!(check(password, encoded).unwrap(), expected, "{encoded}");
        }
        assert!(check("password123", "bcrypt$x").is_err());
    }

    #[tokio::test]
    async fn verifies_own_hashes() {
        let encoded = hash("password123").await.unwrap();
        assert_eq!(
            verify("password123", Some(&encoded)).await.unwrap(),
            Verified::Correct
        );
        assert_eq!(
            verify("password123", Some("!unusable")).await.unwrap(),
            Verified::Incorrect
        );
    }
}
