//! `category` from `recipeyak/category.py`: the store department of an
//! ingredient, by the longest department entry found in its name. The
//! entries are in `category_data.rs`.

use std::collections::HashMap;
use std::sync::LazyLock;

use super::category_data::DEPARTMENTS;
use super::inflect::singularize;

#[derive(Default)]
struct Node {
    children: HashMap<String, Node>,
    /// The department and the entry's length in characters, where an entry
    /// ends.
    end: Option<(&'static str, usize)>,
}

/// `_create_trie`: each entry's singularized words.
static TRIE: LazyLock<Node> = LazyLock::new(|| {
    let mut trie = Node::default();
    for (department, ingredients) in DEPARTMENTS {
        for ingredient in *ingredients {
            let mut node = &mut trie;
            for word in ingredient.replace('-', " ").split_whitespace() {
                node = node.children.entry(singularize(word)).or_default();
            }
            // the first department to claim an entry keeps it
            if node.end.is_none() {
                node.end = Some((department, ingredient.chars().count()));
            }
        }
    }
    trie
});

pub fn category(ingredient: &str) -> &'static str {
    let ingredient = ingredient
        .to_lowercase()
        .replace('-', " ")
        .replace([',', ')', '('], "")
        .replace('’', "'");
    if ingredient.contains("frozen") {
        return "frozen";
    }
    // _search: every entry that matches a run of words, and the longest
    // entry each department matched, in the order departments were found
    let words: Vec<String> = ingredient.split_whitespace().map(singularize).collect();
    let mut longest: Vec<(&'static str, usize)> = Vec::new();
    for start in 0..words.len() {
        let mut node = &*TRIE;
        for word in &words[start..] {
            let Some(next) = node.children.get(word) else {
                break;
            };
            node = next;
            if let Some((department, length)) = node.end {
                match longest.iter_mut().find(|(d, _)| *d == department) {
                    Some((_, max)) => *max = (*max).max(length),
                    None => longest.push((department, length)),
                }
            }
        }
    }
    // the first department with the longest match, like Python's stable sort
    longest
        .iter()
        .fold(
            None,
            |best: Option<(&str, usize)>, &(department, length)| match best {
                Some((_, best_length)) if best_length >= length => best,
                _ => Some((department, length)),
            },
        )
        .map_or("unknown", |(department, _)| department)
}
