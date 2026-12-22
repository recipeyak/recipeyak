//! What Django's auth stores and signs, in its formats, since both servers
//! share the database: Django still serves requests with sessions made here,
//! and is the backup for the endpoints that write them.

pub mod password;
pub mod reset_token;
pub mod session;

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

/// `django.utils.crypto.salted_hmac` with `algorithm="sha256"`.
fn salted_hmac(key_salt: &str, value: &str, secret: &str) -> [u8; 32] {
    let key = Sha256::new()
        .chain_update(key_salt)
        .chain_update(secret)
        .finalize();
    Hmac::<Sha256>::new_from_slice(&key)
        .expect("HMAC takes keys of any length")
        .chain_update(value)
        .finalize()
        .into_bytes()
        .into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
