//! Ingredient quantities, ported from `recipeyak/parsing.py`'s
//! `parse_quantity` and `Quantity`, and `api/base/decimal.py`'s
//! `fmt_decimal`.

use serde::Serialize;
use utoipa::ToSchema;

// In the order of Python's `Unit`, which the schema's enum follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Unit {
    Pound,
    Ounce,
    Gram,
    Kilogram,
    Teaspoon,
    Tablespoon,
    FluidOunce,
    Cup,
    Pint,
    Quart,
    Gallon,
    Liter,
    Milliliter,
    /// "pinch", "sprinkle", "dash", "some", etc.
    Some,
    /// For instance `1 cucumber`.
    None,
    /// "1 bag": not a unit we parse, kept as `unknown_unit`.
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BaseUnit {
    Mass,
    Volume,
    Some,
    None,
    Unknown,
}

const TEASPOON_ML: f64 = 4.92892;
const OUNCE_GRAMS: f64 = 28.34952;

impl Unit {
    pub fn base_unit(self) -> BaseUnit {
        match self {
            Unit::Pound | Unit::Ounce | Unit::Gram | Unit::Kilogram => BaseUnit::Mass,
            Unit::Some => BaseUnit::Some,
            Unit::None => BaseUnit::None,
            Unit::Unknown => BaseUnit::Unknown,
            _ => BaseUnit::Volume,
        }
    }

    /// The unit's size in millilitres or grams.
    fn size(self) -> Option<f64> {
        Some(match self {
            Unit::Milliliter | Unit::Gram => 1.0,
            Unit::Liter | Unit::Kilogram => 1000.0,
            Unit::Teaspoon => TEASPOON_ML,
            Unit::Tablespoon => 3.0 * TEASPOON_ML,
            Unit::FluidOunce => 6.0 * TEASPOON_ML,
            Unit::Cup => 48.0 * TEASPOON_ML,
            Unit::Pint => 96.0 * TEASPOON_ML,
            Unit::Quart => 192.0 * TEASPOON_ML,
            Unit::Gallon => 768.0 * TEASPOON_ML,
            Unit::Ounce => OUNCE_GRAMS,
            Unit::Pound => 16.0 * OUNCE_GRAMS,
            Unit::Some | Unit::None | Unit::Unknown => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quantity {
    pub quantity: f64,
    pub unit: Unit,
    pub unknown_unit: Option<String>,
}

/// Raised by Python's `Quantity.__add__`, which 500s Django's shopping list.
#[derive(Debug)]
pub struct IncompatibleUnits(pub Unit, pub Unit);

impl Quantity {
    fn new(quantity: f64, unit: Unit) -> Self {
        Self {
            quantity,
            unit,
            unknown_unit: None,
        }
    }

    /// `Quantity.__add__`
    pub fn try_add(self, other: Quantity) -> Result<Quantity, IncompatibleUnits> {
        if self.unit == other.unit && self.unit != Unit::Unknown {
            return Ok(Quantity::new(self.quantity + other.quantity, self.unit));
        }
        if self.unit == Unit::Unknown
            && other.unit == Unit::Unknown
            && self.unknown_unit == other.unknown_unit
        {
            return Ok(Quantity {
                quantity: self.quantity + other.quantity,
                unit: Unit::Unknown,
                unknown_unit: self.unknown_unit,
            });
        }
        if self.unit == Unit::Some {
            return Ok(other);
        }
        if other.unit == Unit::Some {
            return Ok(self);
        }
        if self.unit.base_unit() == other.unit.base_unit()
            && let (Some(self_size), Some(other_size)) = (self.unit.size(), other.unit.size())
        {
            let (smallest, size) = if self_size < other_size {
                (self.unit, self_size)
            } else {
                (other.unit, other_size)
            };
            let total = self_size * self.quantity + other_size * other.quantity;
            return Ok(Quantity::new(total / size, smallest));
        }
        Err(IncompatibleUnits(self.unit, other.unit))
    }
}

/// `_get_unit`
pub(super) fn get_unit(val: &str) -> Unit {
    let cased = val.trim();
    let val = cased.to_lowercase();
    let val = val.as_str();
    if val.contains("cup") {
        Unit::Cup
    } else if val == "kg" {
        Unit::Kilogram
    } else if val.contains("gram") {
        Unit::Gram
    } else if val.contains("gallon") {
        Unit::Gallon
    } else if val.contains("ounce") || val == "oz" {
        Unit::Ounce
    } else if val.contains("milliliter") {
        Unit::Milliliter
    } else if cased == "t" || val.contains("tsp") || val.contains("teaspoon") {
        Unit::Teaspoon
    } else if cased == "T" || val.contains("tbs") || val.contains("tablespoon") {
        Unit::Tablespoon
    } else if val.contains("pinch") {
        Unit::Some
    } else if val.contains("lbs") || val.contains("lb") || val.contains("pound") {
        Unit::Pound
    } else if val.contains("quart") {
        Unit::Quart
    } else if val.contains("liter") {
        Unit::Liter
    } else if matches!(val, "some" | "sprinkle" | "dash") {
        Unit::Some
    } else if val.is_empty() {
        Unit::None
    } else {
        Unit::Unknown
    }
}

const UNICODE_FRACTIONS: [(char, &str); 18] = [
    ('½', "1/2"),
    ('⅓', "1/3"),
    ('⅔', "2/3"),
    ('¼', "1/4"),
    ('¾', "3/4"),
    ('⅕', "1/5"),
    ('⅖', "2/5"),
    ('⅗', "3/5"),
    ('⅘', "4/5"),
    ('⅙', "1/6"),
    ('⅚', "5/6"),
    ('⅐', "1/7"),
    ('⅛', "1/8"),
    ('⅜', "3/8"),
    ('⅝', "5/8"),
    ('⅞', "7/8"),
    ('⅑', "1/9"),
    ('⅒', "1/10"),
];

/// `_unicode_fractions_to_ascii`: `1¾` becomes `1 3/4`, not `13/4`.
/// Python's `isdigit` is true for some non-ASCII digits too; this only
/// checks ASCII.
pub fn unicode_fractions_to_ascii(s: &str) -> String {
    let mut output = String::with_capacity(s.len());
    for c in s.chars() {
        match UNICODE_FRACTIONS.iter().find(|(f, _)| *f == c) {
            Some((_, ascii)) => {
                if output
                    .chars()
                    .last()
                    .is_some_and(|last| last.is_ascii_digit())
                {
                    output.push(' ');
                }
                output.push_str(ascii);
            }
            None => output.push(c),
        }
    }
    output
}

/// `_max_quantity`: the 5 of `4-5` or `4 to 5`.
pub fn max_quantity(quantity: &str) -> &str {
    if quantity.contains(" to ") {
        quantity.rsplit(" to ").next().unwrap_or_default()
    } else {
        quantity.rsplit('-').next().unwrap_or_default()
    }
}

/// `_fraction_to_decimal`: `1 1/2` is 1.5. Python also raises on `1/0` and
/// `1/2/3`, which 500s Django's shopping list; here they're unparseable like
/// any other bad quantity.
pub fn fraction_to_decimal(val: &str) -> Option<f64> {
    val.trim()
        .split(' ')
        .map(|part| match part.split_once('/') {
            Some((top, bottom)) => {
                let bottom: f64 = bottom.parse().ok()?;
                (bottom != 0.0).then_some(top.parse::<f64>().ok()? / bottom)
            }
            None => part.parse().ok(),
        })
        .sum()
}

const QUANTITY_CHARS: &str = " /.0123456789";
const MALFORMED_UNITS: [&str; 4] = ["large", "medium", "small", "fresh"];

/// `_parse_quantity`
fn parse_one(val: &str) -> Quantity {
    let value = unicode_fractions_to_ascii(max_quantity(val).trim());
    let mut chars = value.chars();
    let mut quantity = String::new();
    let mut unit = String::new();
    for c in chars.by_ref() {
        if QUANTITY_CHARS.contains(c) {
            quantity.push(c);
        } else {
            unit.push(c);
            break;
        }
    }
    for c in chars {
        if QUANTITY_CHARS.contains(c) {
            break;
        }
        // two units and quantities next to each other
        unit.push(c);
    }
    // misplaced words, e.g. `1 large` `lemon` rather than `1` `large lemon`
    if MALFORMED_UNITS.contains(&unit.as_str()) {
        unit.clear();
    }
    let parsed_unit = get_unit(&unit);
    Quantity {
        // `or Decimal(1)`, so zero is 1 too
        quantity: fraction_to_decimal(&quantity)
            .filter(|q| *q != 0.0)
            .unwrap_or(1.0),
        unit: parsed_unit,
        unknown_unit: (parsed_unit == Unit::Unknown).then_some(unit),
    }
}

/// `parse_quantity`: handles `3 Tablespoon + 1 teaspoon`.
pub fn parse_quantity(val: &str) -> Result<Quantity, IncompatibleUnits> {
    let mut parts = val.split('+');
    let mut quantity = parse_one(parts.next().unwrap_or_default());
    for part in parts {
        quantity = quantity.try_add(parse_one(part))?;
    }
    Ok(quantity)
}

/// `fmt_decimal`: fractions below 1, like `1/3`, and otherwise at most 3
/// decimal places.
pub fn fmt_decimal(d: f64) -> String {
    if d < 1.0 {
        let (num, den) = fraction(d);
        return format!("{num}/{den}");
    }
    let s = format!("{d:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Python's `Fraction(x).limit_denominator()`: `x` as a fraction if one
/// with a denominator of at most a million is exact, else the closest.
fn fraction(x: f64) -> (u64, u64) {
    const MAX_DENOMINATOR: u128 = 1_000_000;
    const SCALE_BITS: i32 = 74;
    if x * (MAX_DENOMINATOR as f64) < 0.5 {
        return (0, 1);
    }
    let error = |(num, den): (u64, u64)| (num as f64 / den as f64 - x).abs();
    let mut dividend = (x * 2f64.powi(SCALE_BITS)) as u128;
    let mut divisor = 1u128 << SCALE_BITS;
    let (mut previous_num, mut previous_den) = (0, 1);
    let (mut num, mut den) = (1, 0);
    loop {
        let quotient = dividend / divisor;
        let next_den = previous_den + quotient * den;
        if next_den > MAX_DENOMINATOR {
            let steps = (MAX_DENOMINATOR - previous_den) / den;
            let bound = (
                (previous_num + steps * num) as u64,
                (previous_den + steps * den) as u64,
            );
            let convergent = (num as u64, den as u64);
            return if error(bound) < error(convergent) {
                bound
            } else {
                convergent
            };
        }
        let next_num = previous_num + quotient * num;
        (previous_num, previous_den) = (num, den);
        (num, den) = (next_num, next_den);
        let convergent = (num as u64, den as u64);
        (dividend, divisor) = (divisor, dividend % divisor);
        if divisor == 0 || error(convergent) <= x * 1e-12 {
            return convergent;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn closest_by_search(x: f64) -> (u64, u64) {
        let candidates = (1..=1_000_000).map(|den| ((x * den as f64).round() as u64, den));
        let error = |&(num, den): &(u64, u64)| (num as f64 / den as f64 - x).abs();
        candidates
            .clone()
            .find(|c| error(c) <= x * 1e-12)
            .or_else(|| candidates.min_by(|a, b| error(a).total_cmp(&error(b))))
            .unwrap()
    }

    #[test]
    fn fraction_matches_searching_every_denominator() {
        for den in 1..=64 {
            for num in 1..den {
                let x = num as f64 / den as f64;
                assert_eq!(fraction(x), closest_by_search(x), "{num}/{den}");
            }
        }
        for x in [
            0.1 + 0.2,
            1.0 / 3.0 + 1.0 / 6.0,
            0.123456789,
            std::f64::consts::FRAC_1_SQRT_2,
            std::f64::consts::FRAC_1_PI,
            0.999999,
            0.9999999,
            0.9999999999999999,
            0.000001,
            0.0000015,
            0.0000004,
            1e-30,
            OUNCE_GRAMS / 100.0,
            TEASPOON_ML / 7.0,
        ] {
            assert_eq!(fraction(x), closest_by_search(x), "{x}");
        }
    }
}
