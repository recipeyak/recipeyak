//! `combine_ingredients` from `recipeyak/combine.py`: totals for the
//! shopping list, one per ingredient and kind of unit.

use indexmap::IndexMap;

use super::inflect::singularize;
use super::quantity::{BaseUnit, IncompatibleUnits, Quantity, parse_quantity};

pub struct Ingredient<'a> {
    pub quantity: &'a str,
    pub name: &'a str,
}

/// Quantities are kept per base unit, so cups and tablespoons add up, and
/// per unknown unit, so "1 bag" and "2 bags" do but "1 bag" and "1 box"
/// don't.
#[derive(PartialEq, Eq, Hash)]
enum Key {
    Base(BaseUnit),
    Unknown(Option<String>),
}

/// Ingredients by name, in the order they first appear. A name is plural if
/// it was ever written that way.
pub fn combine_ingredients(
    ingredients: &[Ingredient],
) -> Result<IndexMap<String, Vec<Quantity>>, IncompatibleUnits> {
    let mut by_name: IndexMap<String, IndexMap<Key, Quantity>> = IndexMap::new();
    let mut plural_name: IndexMap<String, String> = IndexMap::new();

    for ingredient in ingredients {
        let normalized = ingredient.name.replace('-', " ").to_lowercase();
        let quantity = parse_quantity(ingredient.quantity)?;
        let base_unit = quantity.unit.base_unit();
        let name = singularize(&normalized);
        if name != normalized {
            plural_name.insert(name.clone(), normalized);
        }
        let key = if base_unit == BaseUnit::Unknown {
            Key::Unknown(quantity.unknown_unit.clone())
        } else {
            Key::Base(base_unit)
        };
        let quantities = by_name.entry(name).or_default();
        match quantities.get_mut(&key) {
            // updated in place, like assigning to an existing dict key
            Some(total) => *total = total.clone().try_add(quantity)?,
            None => {
                quantities.insert(key, quantity);
            }
        }
    }

    let mut output: IndexMap<String, Vec<Quantity>> = IndexMap::new();
    for (name, quantities) in by_name {
        let name = plural_name.get(&name).cloned().unwrap_or(name);
        output
            .entry(name)
            .or_default()
            .extend(quantities.into_values());
    }
    Ok(output)
}
