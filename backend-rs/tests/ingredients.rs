//! The shopping list's ingredient handling, checked against Django's
//! outputs in `fixtures/ingredients.json` (see `generate_ingredients.py`).

use indexmap::IndexMap;
use recipeyak::ingredients::category::category;
use recipeyak::ingredients::combine::{Ingredient, combine_ingredients};
use recipeyak::ingredients::parse::parse_ingredient;
use recipeyak::ingredients::quantity::{Quantity, fmt_decimal, parse_quantity};
use recipeyak::ingredients::singularize;
use serde_json::{Value, json};

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/ingredients.json")).unwrap()
}

fn as_json(quantity: &Quantity) -> Value {
    json!({
        "quantity": fmt_decimal(quantity.quantity),
        "unit": quantity.unit,
        "unknown_unit": quantity.unknown_unit,
    })
}

/// Collects every mismatch so a failure shows all of them.
fn check(section: &str, mismatches: Vec<String>) {
    assert!(
        mismatches.is_empty(),
        "{} {section} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
}

/// Words Django gets wrong.
#[test]
fn singularize_foods() {
    for (plural, singular) in [
        ("eggs", "egg"),
        ("tomatoes", "tomato"),
        ("leaves", "leaf"),
        ("cookies", "cookie"),
        ("asparagus", "asparagus"),
        ("couscous", "couscous"),
        ("lemongrass", "lemongrass"),
        ("feta", "feta"),
        ("nori", "nori"),
        ("almond flour", "almond flour"),
    ] {
        assert_eq!(singularize(plural), singular);
    }
}

/// Where `category` differs from Django's, through `singularize`: "olive" is
/// found as "olives", and "beeves" isn't "beef".
const CATEGORY_CHANGES: [(&str, &str); 2] = [("olive", "condiments"), ("beeves", "unknown")];

#[test]
fn category_matches_django() {
    let mismatches = fixture()["category"]
        .as_object()
        .unwrap()
        .iter()
        .filter_map(|(name, expected)| {
            let actual = category(name);
            let expected = CATEGORY_CHANGES
                .iter()
                .find(|(n, _)| n == name)
                .map_or(expected.as_str().unwrap(), |(_, changed)| changed);
            (actual != expected).then(|| format!("{name:?}: {actual:?} != {expected}"))
        })
        .collect();
    check("category", mismatches);
}

#[test]
fn parse_quantity_matches_django() {
    let mismatches = fixture()["parse_quantity"]
        .as_object()
        .unwrap()
        .iter()
        .filter_map(|(text, expected)| {
            let actual = match parse_quantity(text) {
                Ok(quantity) => as_json(&quantity),
                Err(_) => json!("incompatible"),
            };
            let expected = match expected.as_str() {
                // Django 500s on 1/0 and 1/2/3; here they're unparseable, so 1
                Some(error) if error.starts_with("error:") => {
                    if actual["quantity"] != "1" {
                        return Some(format!("{text:?}: {actual} isn't 1"));
                    }
                    return None;
                }
                _ => expected.clone(),
            };
            (actual != expected).then(|| format!("{text:?}: {actual} != {expected}"))
        })
        .collect();
    check("parse_quantity", mismatches);
}

/// Where `fmt_decimal` deliberately differs from Django's: Python prints
/// round tens in scientific notation, and rounds a 4th decimal of exactly 5
/// to even.
const FMT_DECIMAL_CHANGES: [(&str, &str); 5] = [
    ("10.0001", "10"),
    ("20.0003", "20"),
    ("100.0004", "100"),
    ("999.9995", "1000"),
    ("2.0045", "2.005"),
];

#[test]
fn fmt_decimal_matches_django() {
    let mismatches = fixture()["fmt_decimal"]
        .as_object()
        .unwrap()
        .iter()
        .filter_map(|(value, expected)| {
            let actual = fmt_decimal(value.parse().unwrap());
            let expected = FMT_DECIMAL_CHANGES
                .iter()
                .find(|(v, _)| v == value)
                .map_or(expected.as_str().unwrap(), |(_, changed)| changed);
            (actual != expected).then(|| format!("{value}: {actual:?} != {expected}"))
        })
        .collect();
    check("fmt_decimal", mismatches);
}

/// Django's result for a combination, in its order.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Combined {
    Ingredients(IndexMap<String, Vec<Value>>),
    Error(String),
}

#[derive(serde::Deserialize)]
struct CombineCase {
    ingredients: Vec<(String, String)>,
    result: Combined,
}

#[derive(serde::Deserialize)]
struct CombineFixture {
    combine: Vec<CombineCase>,
}

#[test]
fn combine_matches_django() {
    // parsed into IndexMaps, since serde_json's maps would sort the names
    let fixture: CombineFixture =
        serde_json::from_str(include_str!("fixtures/ingredients.json")).unwrap();
    let mismatches = fixture
        .combine
        .iter()
        .filter_map(|case| {
            let ingredients: Vec<Ingredient> = case
                .ingredients
                .iter()
                .map(|(quantity, name)| Ingredient { quantity, name })
                .collect();
            let (actual, expected) = match (combine_ingredients(&ingredients), &case.result) {
                (Ok(combined), Combined::Ingredients(expected)) => {
                    let actual: Vec<(String, Vec<Value>)> = combined
                        .iter()
                        .map(|(name, quantities)| {
                            (name.clone(), quantities.iter().map(as_json).collect())
                        })
                        .collect();
                    let expected: Vec<(String, Vec<Value>)> = expected
                        .iter()
                        .map(|(n, q)| (n.clone(), q.clone()))
                        .collect();
                    (format!("{actual:?}"), format!("{expected:?}"))
                }
                (Err(_), Combined::Error(error)) if error == "incompatible" => return None,
                (actual, _) => (
                    format!(
                        "{:?}",
                        actual
                            .map(|c| c.keys().cloned().collect::<Vec<_>>())
                            .map_err(|_| "incompatible")
                    ),
                    format!(
                        "{:?}",
                        match &case.result {
                            Combined::Ingredients(map) =>
                                format!("{:?}", map.keys().collect::<Vec<_>>()),
                            Combined::Error(error) => error.clone(),
                        }
                    ),
                ),
            };
            (actual != expected)
                .then(|| format!("{:?}:\n  {actual}\n  {expected}", case.ingredients))
        })
        .collect();
    check("combine", mismatches);
}

#[test]
fn parse_ingredient_matches_django() {
    let mismatches = fixture()["parse_ingredient"]
        .as_object()
        .unwrap()
        .iter()
        // null where Django raises an IndexError
        .filter(|(_, expected)| !expected.is_null())
        .filter_map(|(text, expected)| {
            let parsed = parse_ingredient(text);
            let actual = json!([
                parsed.quantity,
                parsed.name,
                parsed.description,
                parsed.optional
            ]);
            (actual != *expected).then(|| format!("{text:?}: {actual} != {expected}"))
        })
        .collect();
    check("parse_ingredient", mismatches);
}
