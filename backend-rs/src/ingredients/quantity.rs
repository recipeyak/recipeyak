//! Ingredient quantities, ported from `recipeyak/parsing.py`'s
//! `parse_quantity` and `Quantity`, and `api/base/decimal.py`'s
//! `fmt_decimal`.
//!
//! Python's `Decimal` rounds every operation to 28 significant digits,
//! half-even, so [`ctx`] does the same after each one here, and the unit
//! constants are the exact values Python computed.

use std::num::NonZeroU64;
use std::str::FromStr;
use std::sync::LazyLock;

use bigdecimal::num_bigint::BigInt;
use bigdecimal::num_traits::{One, Signed, Zero};
use bigdecimal::{BigDecimal, RoundingMode};
use num_integer::Integer;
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

/// `str(Decimal(...))` of `_VOLUME` and `_MASS` as Python computes them:
/// teaspoons and ounces from floats, with every digit, and the rest
/// multiplied from them and rounded to 28 digits.
fn volume_ml(unit: Unit) -> Option<&'static BigDecimal> {
    static TABLE: LazyLock<Vec<(Unit, BigDecimal)>> = LazyLock::new(|| {
        [
            (Unit::Milliliter, "1"),
            (
                Unit::Teaspoon,
                "4.9289199999999997459099176921881735324859619140625",
            ),
            (Unit::Tablespoon, "14.78675999999999923772975308"),
            (Unit::FluidOunce, "29.57351999999999847545950616"),
            (Unit::Cup, "236.5881599999999878036760493"),
            (Unit::Pint, "473.1763199999999756073520986"),
            (Unit::Quart, "946.3526399999999512147041972"),
            (Unit::Liter, "1000"),
            (Unit::Gallon, "3785.410559999999804858816789"),
        ]
        .into_iter()
        .map(|(unit, ml)| (unit, BigDecimal::from_str(ml).unwrap()))
        .collect()
    });
    TABLE.iter().find(|(u, _)| *u == unit).map(|(_, ml)| ml)
}

fn mass_grams(unit: Unit) -> Option<&'static BigDecimal> {
    static TABLE: LazyLock<Vec<(Unit, BigDecimal)>> = LazyLock::new(|| {
        [
            (Unit::Gram, "1"),
            (
                Unit::Ounce,
                "28.3495199999999982765075401403009891510009765625",
            ),
            (Unit::Pound, "453.5923199999999724241206422"),
            (Unit::Kilogram, "1000"),
        ]
        .into_iter()
        .map(|(unit, grams)| (unit, BigDecimal::from_str(grams).unwrap()))
        .collect()
    });
    TABLE
        .iter()
        .find(|(u, _)| *u == unit)
        .map(|(_, grams)| grams)
}

impl Unit {
    pub fn base_unit(self) -> BaseUnit {
        if volume_ml(self).is_some() {
            BaseUnit::Volume
        } else if mass_grams(self).is_some() {
            BaseUnit::Mass
        } else {
            match self {
                Unit::Some => BaseUnit::Some,
                Unit::None => BaseUnit::None,
                _ => BaseUnit::Unknown,
            }
        }
    }

    /// The unit's size in its base unit, for volumes and masses.
    fn size(self) -> Option<&'static BigDecimal> {
        volume_ml(self).or_else(|| mass_grams(self))
    }
}

/// Python's decimal context: 28 significant digits, half-even.
fn ctx(value: BigDecimal) -> BigDecimal {
    value.with_precision_round(NonZeroU64::new(28).unwrap(), RoundingMode::HalfEven)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Quantity {
    pub quantity: BigDecimal,
    pub unit: Unit,
    pub unknown_unit: Option<String>,
}

/// Raised by Python's `Quantity.__add__`, which 500s Django's shopping list.
#[derive(Debug)]
pub struct IncompatibleUnits(pub Unit, pub Unit);

impl Quantity {
    fn new(quantity: BigDecimal, unit: Unit) -> Self {
        Self {
            quantity,
            unit,
            unknown_unit: None,
        }
    }

    /// `Quantity.__add__`
    pub fn try_add(self, other: Quantity) -> Result<Quantity, IncompatibleUnits> {
        if self.unit == other.unit && self.unit != Unit::Unknown {
            return Ok(Quantity::new(
                ctx(self.quantity + other.quantity),
                self.unit,
            ));
        }
        if self.unit == Unit::Unknown
            && other.unit == Unit::Unknown
            && self.unknown_unit == other.unknown_unit
        {
            return Ok(Quantity {
                quantity: ctx(self.quantity + other.quantity),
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
        if self.unit.base_unit() == other.unit.base_unit() {
            let (Some(self_size), Some(other_size)) = (self.unit.size(), other.unit.size()) else {
                return Err(IncompatibleUnits(self.unit, other.unit));
            };
            let smallest = if self_size < other_size {
                self.unit
            } else {
                other.unit
            };
            let base = ctx(ctx(self_size * &self.quantity) + ctx(other_size * &other.quantity));
            let size = smallest.size().expect("a volume or mass");
            return Ok(Quantity::new(ctx(base / size), smallest));
        }
        Err(IncompatibleUnits(self.unit, other.unit))
    }
}

/// `_get_unit`
fn get_unit(val: &str) -> Unit {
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
fn max_quantity(quantity: &str) -> &str {
    if quantity.contains(" to ") {
        quantity.rsplit(" to ").next().unwrap_or_default()
    } else {
        quantity.rsplit('-').next().unwrap_or_default()
    }
}

/// `Decimal(s)` for the characters `_parse_quantity` keeps: digits and at
/// most one `.`, with a digit on one side of it.
fn parse_decimal(s: &str) -> Option<BigDecimal> {
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    let digits = |part: &str| part.chars().all(|c| c.is_ascii_digit());
    if (whole.is_empty() && fraction.is_empty()) || !digits(whole) || !digits(fraction) {
        return None;
    }
    BigDecimal::from_str(&format!(
        "{}.{}",
        if whole.is_empty() { "0" } else { whole },
        if fraction.is_empty() { "0" } else { fraction }
    ))
    .ok()
}

/// `_fraction_to_decimal`: `1 1/2` is 1.5. Python also raises on `1/0` and
/// `1/2/3`, which 500s Django's shopping list; here they're unparseable like
/// any other bad quantity.
fn fraction_to_decimal(val: &str) -> Option<BigDecimal> {
    let mut total = BigDecimal::zero();
    for part in val.trim().split(' ') {
        let value = match part.split_once('/') {
            Some((top, bottom)) => {
                let (top, bottom) = (parse_decimal(top)?, parse_decimal(bottom)?);
                if bottom.is_zero() {
                    return None;
                }
                ctx(top / bottom)
            }
            None => parse_decimal(part)?,
        };
        total = ctx(total + value);
    }
    Some(total)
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
            .filter(|q| !q.is_zero())
            .unwrap_or_else(BigDecimal::one),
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
/// decimal places. Like Python's, a value that rounds to a multiple of 10,
/// like 10.0001, comes out in scientific notation, `1E+1`.
pub fn fmt_decimal(d: &BigDecimal) -> String {
    if *d < BigDecimal::one() {
        // Fraction(d).limit_denominator()
        let (num, den) = limit_denominator(exact_ratio(d), &BigInt::from(1_000_000));
        return format!("{num}/{den}");
    }
    let d = d.with_scale_round(8, RoundingMode::HalfEven);
    if d.is_integer() {
        return d
            .with_scale_round(0, RoundingMode::HalfEven)
            .to_plain_string();
    }
    let rounded = d.normalized().with_scale_round(3, RoundingMode::HalfEven);
    python_str(&rounded.normalized())
}

/// The decimal as a reduced fraction.
fn exact_ratio(d: &BigDecimal) -> (BigInt, BigInt) {
    let (digits, scale) = d.as_bigint_and_exponent();
    let (num, den) = if scale >= 0 {
        (digits, BigInt::from(10).pow(scale as u32))
    } else {
        (
            digits * BigInt::from(10).pow((-scale) as u32),
            BigInt::one(),
        )
    };
    let gcd = num.gcd(&den);
    (num / &gcd, den / &gcd)
}

/// `Fraction.limit_denominator`: the closest fraction with a denominator of
/// at most `max_den`.
fn limit_denominator((num, den): (BigInt, BigInt), max_den: &BigInt) -> (BigInt, BigInt) {
    if den <= *max_den {
        return (num, den);
    }
    let (mut p0, mut q0, mut p1, mut q1) =
        (BigInt::zero(), BigInt::one(), BigInt::one(), BigInt::zero());
    let (mut n, mut d) = (num.clone(), den.clone());
    loop {
        let a = n.div_floor(&d);
        let q2 = &q0 + &a * &q1;
        if q2 > *max_den {
            break;
        }
        let p2 = &p0 + &a * &p1;
        (p0, q0, p1, q1) = (p1, q1, p2, q2);
        let r = &n - &a * &d;
        (n, d) = (d, r);
    }
    let k = (max_den - &q0).div_floor(&q1);
    if BigInt::from(2) * &d * (&q0 + &k * &q1) <= den {
        (p1, q1)
    } else {
        (&p0 + &k * &p1, &q0 + &k * &q1)
    }
}

/// Python's `str(Decimal)`: plain unless the exponent is positive or the
/// number is very small, then scientific, like `1E+1` or `1.2E+2`.
fn python_str(d: &BigDecimal) -> String {
    let (digits, scale) = d.as_bigint_and_exponent();
    let negative = digits.is_negative();
    let digits = digits.abs().to_string();
    let exponent = -scale;
    let adjusted = exponent + digits.len() as i64 - 1;
    let body = if exponent <= 0 && adjusted >= -6 {
        if exponent == 0 {
            digits
        } else {
            let places = (-exponent) as usize;
            let padded = format!("{digits:0>width$}", width = places + 1);
            let (whole, fraction) = padded.split_at(padded.len() - places);
            format!("{whole}.{fraction}")
        }
    } else {
        let (first, rest) = digits.split_at(1);
        let mantissa = if rest.is_empty() {
            first.to_owned()
        } else {
            format!("{first}.{rest}")
        };
        let sign = if adjusted >= 0 { "+" } else { "" };
        format!("{mantissa}E{sign}{adjusted}")
    };
    if negative { format!("-{body}") } else { body }
}
