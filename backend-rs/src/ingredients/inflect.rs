//! `singularize` from `recipeyak/inflect.py` (from the Pattern library),
//! for combining "eggs" with "egg". Its tables are in `inflect_data.rs`.

use std::sync::LazyLock;

use regex::{NoExpand, Regex};

use super::inflect_data::{
    PLURAL_PREPOSITIONS, SINGULAR_IE, SINGULAR_IRREGULAR, SINGULAR_RULES, SINGULAR_UNCOUNTABLE,
    SINGULAR_UNINFLECTED,
};

static IRREGULAR: LazyLock<Vec<(&str, Regex, &str)>> = LazyLock::new(|| {
    SINGULAR_IRREGULAR
        .iter()
        .map(|(plural, singular)| {
            let re = Regex::new(&format!("(?i){plural}$")).unwrap();
            (*plural, re, *singular)
        })
        .collect()
});

static RULES: LazyLock<Vec<(Regex, &str)>> = LazyLock::new(|| {
    SINGULAR_RULES
        .iter()
        .map(|(pattern, replacement)| (Regex::new(pattern).unwrap(), *replacement))
        .collect()
});

/// Returns the singular of a word, or of the last word of a phrase.
pub fn singularize(word: &str) -> String {
    // compound words, e.g. mothers-in-law
    if word.contains('-') {
        let parts: Vec<&str> = word.split('-').collect();
        if parts.len() > 1 && PLURAL_PREPOSITIONS.contains(&parts[1]) {
            return format!("{}-{}", singularize(parts[0]), parts[1..].join("-"));
        }
    }
    let normalized = word.to_lowercase();
    // dogs' => dog's
    if let Some(stem) = word.strip_suffix('\'') {
        return format!("{}'s", singularize(stem));
    }
    // Python checks whether each entry ends with the word, not the reverse.
    if SINGULAR_UNINFLECTED
        .iter()
        .chain(SINGULAR_UNCOUNTABLE)
        .any(|x| x.ends_with(&normalized))
    {
        return word.to_owned();
    }
    if SINGULAR_IE
        .iter()
        .any(|x| normalized.ends_with(&format!("{x}s")))
    {
        return normalized;
    }
    for (plural, re, singular) in IRREGULAR.iter() {
        if normalized.ends_with(plural) {
            return re.replace_all(word, NoExpand(singular)).into_owned();
        }
    }
    for (re, replacement) in RULES.iter() {
        if re.is_match(word) {
            return re.replace_all(word, *replacement).into_owned();
        }
    }
    word.to_owned()
}
