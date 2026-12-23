//! Ingredient text handling ported from Django: quantities and units,
//! singular names, store departments, and combining them for the shopping
//! list.

pub mod category;
mod category_data;
pub mod combine;
pub mod parse;
pub mod quantity;

/// "eggs" is "egg", for combining and categorising ingredients. Django uses
/// the Pattern library's rules, which turn "asparagus" into "asparagu".
pub fn singularize(word: &str) -> String {
    pluralizer::pluralize(word, 1, false)
}
