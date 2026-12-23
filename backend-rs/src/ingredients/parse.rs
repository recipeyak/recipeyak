//! Splits an ingredient like "2 garlic cloves, grated" into its parts, ported
//! from `recipeyak/parsing.py`'s `parse_ingredient`.

use super::quantity::{Unit, get_unit, unicode_fractions_to_ascii};

#[derive(Clone, Debug, PartialEq)]
pub struct ParsedIngredient {
    pub quantity: String,
    pub name: String,
    pub description: String,
    pub optional: bool,
}

/// `_UNIT_TO_ALIASES`, matched ignoring case.
const UNITS: [&str; 39] = [
    "cup",
    "cups",
    "kg",
    "kgs",
    "kilogram",
    "kilograms",
    "gram",
    "grams",
    "g",
    "gal",
    "gallon",
    "gallons",
    "oz",
    "ounce",
    "ounces",
    "milliliter",
    "ml",
    "tsp",
    "teaspoon",
    "teaspoons",
    "t",
    "tablespoon",
    "tablespoons",
    "tbsp",
    "tbs",
    "pound",
    "pounds",
    "lbs",
    "lb",
    "pinch",
    "pinch of",
    "some",
    "sprinkle",
    "dash",
    "quart",
    "quarts",
    "liter",
    "liters",
    "l",
];

/// Words that a comma can follow without ending the name, like "skinless,
/// boneless chicken".
const NON_INGREDIENT_NAMES: [&str; 15] = [
    "large", "medium", "small", "bone-in", "skin-on", "fresh", "cooked", "raw", "frozen",
    "skinless", "boneless", "salted", "roasted", "soft", "sturdy",
];

fn starts_with(chars: &[char], prefix: &str) -> bool {
    let mut chars = chars.iter();
    prefix
        .chars()
        .all(|p| chars.next().is_some_and(|c| c.eq_ignore_ascii_case(&p)))
}

/// The length of the longest unit the text starts with. The unit has to be
/// followed by a space, or a slash as in `2 Tablespoons/30 grams`.
fn unit_len(chars: &[char]) -> Option<usize> {
    UNITS
        .iter()
        .filter(|unit| starts_with(chars, unit) && matches!(chars.get(unit.len()), Some(' ' | '/')))
        .map(|unit| unit.len())
        .max()
}

/// `_parse_quantity_name`: "1 cup flour" is "1 cup" and "flour".
fn parse_quantity_name(text: &str) -> (String, String) {
    let value: Vec<char> = unicode_fractions_to_ascii(text.trim()).chars().collect();
    let mut quantity = String::new();
    let mut idx = 0;
    while let Some(&c) = value.get(idx) {
        if c.is_ascii_digit() || matches!(c, '/' | '.' | '-') || c.is_whitespace() {
            quantity.push(c);
            idx += 1;
            continue;
        }
        // the range in "7 to 8 cups"
        if idx > 0 && starts_with(&value[idx - 1..], " to ") {
            quantity.push_str("to ");
            idx += 3;
            continue;
        }
        let Some(len) = unit_len(&value[idx..]) else {
            break;
        };
        quantity.extend(&value[idx..idx + len]);
        idx += len;
        if value.get(idx) == Some(&' ') {
            quantity.push(' ');
            idx += 1;
        }
        // "12 ounces (about 4 to 6 thighs)"
        if value.get(idx) == Some(&'(') {
            let end = value[idx..]
                .iter()
                .position(|c| *c == ')')
                .map_or(value.len(), |len| idx + len + 1);
            quantity.extend(&value[idx..end]);
            idx = end;
        }
        // Another quantity follows, like "1/2 cup (8 Tablespoons)/115 grams"
        // or "2 Tablespoons plus 1/2 teaspoon".
        if value.get(idx) == Some(&'/') {
            continue;
        }
        let Some(conjunction) = ["plus", "+"]
            .into_iter()
            .find(|word| starts_with(&value[idx..], word))
        else {
            break;
        };
        quantity.push_str(conjunction);
        idx += conjunction.len();
    }
    let name: String = value[idx..].iter().collect();
    (quantity.trim().to_owned(), name.trim().to_owned())
}

/// `_parse_name_description`: splits at the first comma that isn't part of
/// the name.
fn parse_name_description(text: &str) -> (String, String) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut name = Vec::new();
    let mut inside_paren = false;
    for (i, word) in words.iter().enumerate() {
        if word.starts_with('(') {
            inside_paren = true;
        }
        if word.contains(')') {
            inside_paren = false;
        }
        let Some(stripped) = word.strip_suffix(',').filter(|_| !inside_paren) else {
            name.push(*word);
            continue;
        };
        if NON_INGREDIENT_NAMES.contains(&stripped) {
            name.push(*word);
        } else if get_unit(stripped) != Unit::Unknown {
            name.push(stripped);
        } else if words.get(i + 1) == Some(&"or") {
            // options, like "argan oil, or walnut or peanut oil"
            name.push(*word);
        } else {
            name.push(stripped);
            return (name.join(" "), words[i + 1..].join(" "));
        }
    }
    (name.join(" "), String::new())
}

/// `_normalize_name`: "Kosher salt" is "kosher salt", but "Some Other Stuff"
/// stays as it is.
fn normalize_name(text: &str) -> String {
    let text = text.trim();
    let mut words = text.split_whitespace();
    let starts = |word: &str, check: fn(char) -> bool| word.chars().next().is_some_and(check);
    if words
        .next()
        .is_some_and(|word| starts(word, char::is_uppercase))
        && words.all(|word| starts(word, char::is_lowercase))
    {
        return text.to_lowercase();
    }
    text.to_owned()
}

/// `parse_ingredient`
pub fn parse_ingredient(text: &str) -> ParsedIngredient {
    let (quantity_name, mut description) = parse_name_description(text);
    let (quantity, mut name) = parse_quantity_name(&quantity_name);
    let optional = text.to_lowercase().contains("optional");
    if optional {
        for suffix in [
            "(optional)",
            "[optional]",
            "optional",
            "(Optional)",
            "[Optional]",
            "Optional",
        ] {
            if let Some(rest) = description.strip_suffix(suffix) {
                description = rest.to_owned();
                break;
            }
            if let Some(rest) = name.strip_suffix(suffix) {
                name = rest.to_owned();
                break;
            }
        }
    }
    ParsedIngredient {
        // An empty quantity looks odd in the UI.
        quantity: if quantity.is_empty() {
            "some".into()
        } else {
            quantity
        },
        name: normalize_name(&name),
        description: description.trim().to_owned(),
        optional,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_quantity_and_name() {
        for (text, quantity, name) in [
            (
                "1 cup plain whole-milk yogurt",
                "1 cup",
                "plain whole-milk yogurt",
            ),
            ("fine sea salt", "", "fine sea salt"),
            (
                "12 ounces (about 4 to 5) skinless, boneless chicken thighs",
                "12 ounces (about 4 to 5)",
                "skinless, boneless chicken thighs",
            ),
            (
                "1 1/2 teaspoons minced fresh thyme (or 1/2 teaspoon dried thyme)",
                "1 1/2 teaspoons",
                "minced fresh thyme (or 1/2 teaspoon dried thyme)",
            ),
            ("1g water", "1g", "water"),
            (
                "1-3 lbs ground turkey breast",
                "1-3 lbs",
                "ground turkey breast",
            ),
            ("7 to 8 cups poison", "7 to 8 cups", "poison"),
            ("Pinch of ground cardamom", "Pinch of", "ground cardamom"),
            (
                "2 Tablespoons plus 1/2 teaspoon extra-virgin olive oil",
                "2 Tablespoons plus 1/2 teaspoon",
                "extra-virgin olive oil",
            ),
            (
                "2 Tablespoons + 1/2 teaspoon extra-virgin olive oil",
                "2 Tablespoons + 1/2 teaspoon",
                "extra-virgin olive oil",
            ),
            (
                "1/2 cup (8 Tablespoons)/115 grams unsalted butter, very soft",
                "1/2 cup (8 Tablespoons)/115 grams",
                "unsalted butter, very soft",
            ),
            // These raise an IndexError in Python.
            ("1 cup (8 ounces)", "1 cup (8 ounces)", ""),
            ("1 cup (8 ounces", "1 cup (8 ounces", ""),
        ] {
            assert_eq!(
                parse_quantity_name(text),
                (quantity.to_owned(), name.to_owned()),
                "{text}"
            );
        }
    }

    #[test]
    fn splits_name_and_description() {
        for (text, name, description) in [
            (
                "½ jalapeño pepper, seeded, ribs removed",
                "½ jalapeño pepper",
                "seeded, ribs removed",
            ),
            (
                "2 pounds (900g) bone-in, skin-on chicken thighs",
                "2 pounds (900g) bone-in, skin-on chicken thighs",
                "",
            ),
            (
                "2 Tablespoons/30 grams argan oil, or walnut or peanut oil",
                "2 Tablespoons/30 grams argan oil, or walnut or peanut oil",
                "",
            ),
            (
                "2 pounds mixed mushrooms (cremini, oyster, shitake), trimmed or stemmed",
                "2 pounds mixed mushrooms (cremini, oyster, shitake)",
                "trimmed or stemmed",
            ),
        ] {
            assert_eq!(
                parse_name_description(text),
                (name.to_owned(), description.to_owned()),
                "{text}"
            );
        }
    }

    #[test]
    fn parses_ingredients() {
        for (text, quantity, name, description, optional) in [
            ("fine sea salt", "some", "fine sea salt", "", false),
            (
                "2 garlic cloves, grated",
                "2",
                "garlic cloves",
                "grated",
                false,
            ),
            (
                "Chopped fresh parsley, for serving (optional)",
                "some",
                "chopped fresh parsley",
                "for serving",
                true,
            ),
            (
                "Pinch of ground cardamom (optional)",
                "Pinch of",
                "ground cardamom",
                "",
                true,
            ),
            (
                "½ jalapeño pepper, seeded, ribs removed",
                "1/2",
                "jalapeño pepper",
                "seeded, ribs removed",
                false,
            ),
        ] {
            assert_eq!(
                parse_ingredient(text),
                ParsedIngredient {
                    quantity: quantity.into(),
                    name: name.into(),
                    description: description.into(),
                    optional,
                },
                "{text}"
            );
        }
    }
}
