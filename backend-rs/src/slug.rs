//! Django's `slugify`: ASCII only, lowercase, words joined by `-`.

use unicode_normalization::UnicodeNormalization;

/// Python's `\s` in a string that's already ASCII.
fn is_space(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r' | '\x1c'..='\x1f'
    )
}

pub fn slugify(value: &str) -> String {
    // NFKD, then drop what isn't ASCII, so é becomes e
    let ascii: String = value.nfkd().filter(char::is_ascii).collect();
    // [^\w\s-] removed
    let kept: String = ascii
        .to_lowercase()
        .chars()
        .filter(|&c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || is_space(c))
        .collect();
    // [-\s]+ to -
    let mut slug = String::with_capacity(kept.len() + 1);
    let mut in_run = false;
    for c in kept.chars() {
        if c == '-' || is_space(c) {
            if !in_run {
                slug.push('-');
            }
            in_run = true;
        } else {
            slug.push(c);
            in_run = false;
        }
    }
    slug.trim_matches(['-', '_']).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values from Django's `slugify`.
    #[test]
    fn matches_django() {
        let cases = [
            ("Lemon Yogurt Cheesecake", "lemon-yogurt-cheesecake"),
            ("Crème brûlée", "creme-brulee"),
            ("  Mac & Cheese -- Baked!  ", "mac-cheese-baked"),
            ("_under_scores_", "under_scores"),
            ("Pho (Bò) 🍜 ", "pho-bo"),
            ("ﬁve½", "five12"),
            ("", ""),
        ];
        for (value, expected) in cases {
            assert_eq!(slugify(value), expected, "{value:?}");
        }
    }
}
