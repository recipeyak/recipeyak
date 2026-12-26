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
    let mut slug = String::with_capacity(value.len());
    // NFKD, then drop what isn't ASCII, so é becomes e
    for c in value.nfkd().filter(char::is_ascii) {
        if c == '-' || is_space(c) {
            // [-\s]+ to -
            if !slug.is_empty() && !slug.ends_with('-') {
                slug.push('-');
            }
        } else if c.is_ascii_alphanumeric() || (c == '_' && !slug.is_empty()) {
            slug.push(c.to_ascii_lowercase());
        }
    }
    slug.truncate(slug.trim_end_matches(['-', '_']).len());
    slug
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
