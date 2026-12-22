use rand::RngExt;
use rand::distr::Alphanumeric;

/// `django.utils.crypto.get_random_string`
pub fn random_string(length: usize) -> String {
    rand::rng()
        .sample_iter(Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

/// `get_random_ical_id`, a membership's `calendar_secret_key`.
pub fn calendar_secret_key() -> String {
    random_string(48)
}
