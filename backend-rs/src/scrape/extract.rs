//! Reads a recipe out of a page's HTML, without fetching anything. Replaces
//! Django's `recipe_scrapers`: nearly every recipe site has schema.org data,
//! so this uses that rather than having code for each site. The exceptions are
//! ingredient groups, which schema.org has no field for, and NYT Cooking's
//! tips.

use std::sync::LazyLock;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use regex::Regex;
use scraper::{Html, Selector};
use serde::Serialize;
use serde_json::Value;
use url::Url;

use super::duration::{format_minutes, parse_minutes};
use super::schema_org::{Object, SchemaOrg, first, is_type};
use crate::ingredients::quantity::unicode_fractions_to_ascii;

#[derive(Debug, PartialEq, Serialize)]
pub struct ExtractedRecipe {
    pub title: String,
    pub author: Option<String>,
    pub total_time: Option<String>,
    pub yields: Option<String>,
    pub ingredient_groups: Vec<IngredientGroup>,
    pub instructions: Vec<String>,
    pub canonical_url: String,
    /// Copies of the main image, best guess first.
    pub image_urls: Vec<Url>,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct IngredientGroup {
    pub name: Option<String>,
    pub ingredients: Vec<String>,
}

/// For selectors known to be valid.
pub fn selector(css: &str) -> Selector {
    Selector::parse(css).unwrap_or_else(|err| panic!("invalid selector {css}: {err}"))
}

/// `None` when the page doesn't have a recipe.
pub fn extract_recipe(html: &str, url: &Url) -> Option<ExtractedRecipe> {
    let html = Html::parse_document(html);
    let schema = SchemaOrg::find(&html)?;
    let title = title(&html, &schema)?;
    let ingredients = ingredients(&schema);
    let mut instructions = instructions(&schema);
    instructions.extend(tips(&html));
    Some(ExtractedRecipe {
        title,
        author: schema.author().and_then(clean),
        total_time: total_time(&schema),
        yields: yields(&schema),
        ingredient_groups: ingredient_groups(&html, ingredients),
        instructions,
        canonical_url: canonical_url(&html, url),
        image_urls: image_urls(&html, &schema, url),
    })
}

/// Text without markup, entities or repeated whitespace. `None` when there's
/// nothing left.
fn clean(text: &str) -> Option<String> {
    tidy(&html_to_text(text))
}

/// The lines of a block of text, which can be HTML.
fn lines(text: &str) -> Vec<String> {
    html_to_text(text).lines().filter_map(tidy).collect()
}

/// Has a newline wherever a browser would start a new line, so words on either
/// side of a `<br>` don't run together.
fn html_to_text(html: &str) -> String {
    // Some sites escape their text more than once.
    let mut text = html.to_owned();
    for _ in 0..3 {
        let parsed = parse_text(&text);
        if parsed == text {
            break;
        }
        text = parsed;
    }
    text
}

fn parse_text(html: &str) -> String {
    let mut text = String::new();
    for node in Html::parse_fragment(html).root_element().descendants() {
        let on_new_line = [Some(node), node.prev_sibling()]
            .into_iter()
            .flatten()
            .filter_map(|node| node.value().as_element())
            .any(|element| {
                matches!(
                    element.name(),
                    "br" | "p" | "div" | "li" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6"
                )
            });
        if on_new_line {
            text.push('\n');
        }
        if let Some(part) = node.value().as_text() {
            text.push_str(part);
        }
    }
    text
}

fn tidy(text: &str) -> Option<String> {
    // Postgres can't store NUL.
    let text = text.replace(['\0', '\u{200b}'], "");
    let mut text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if text.contains("((") && text.contains("))") {
        text = text.replace("((", "(").replace("))", ")");
    }
    (!text.is_empty()).then_some(text)
}

/// The value as text, for fields that are sometimes numbers.
fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => clean(text),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn meta(html: &Html, property: &str) -> Option<String> {
    let css = format!(r#"meta[property="{property}"][content], meta[name="{property}"][content]"#);
    let content = html.select(&selector(&css)).next()?.attr("content")?.trim();
    (!content.is_empty()).then(|| content.to_owned())
}

fn title(html: &Html, schema: &SchemaOrg) -> Option<String> {
    let title = schema
        .get(&["name", "headline"])
        .and_then(first)
        .and_then(text);
    title.or_else(|| clean(&meta(html, "og:title")?))
}

fn total_time(schema: &SchemaOrg) -> Option<String> {
    let minutes = |key| {
        let value = first(schema.get(&[key])?)?;
        // a range, as a QuantitativeValue
        let value = value.get("maxValue").unwrap_or(value);
        parse_minutes(&text(value)?)
    };
    let total = minutes("totalTime").or_else(|| {
        Some(minutes("prepTime").unwrap_or(0) + minutes("cookTime").unwrap_or(0))
            .filter(|total| *total > 0)
    })?;
    Some(format_minutes(total))
}

fn yields(schema: &SchemaOrg) -> Option<String> {
    static PREFIX: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?i)^(serves|servings|makes|creates)\b:?\s*").unwrap());
    let yields = text(first(schema.get(&["recipeYield", "yield"])?)?)?;
    let stripped = PREFIX.replace(&yields, "");
    (!stripped.is_empty()).then(|| stripped.into_owned())
}

fn ingredients(schema: &SchemaOrg) -> Vec<String> {
    match schema.get(&["recipeIngredient", "ingredients"]) {
        // a list with a list per group
        Some(Value::Array(values)) => values
            .iter()
            .flat_map(|value| match value {
                Value::Array(values) => values.as_slice(),
                value => std::slice::from_ref(value),
            })
            .filter_map(ingredient)
            .collect(),
        Some(Value::String(text)) => lines(text),
        Some(value) => ingredient(value).into_iter().collect(),
        None => Vec::new(),
    }
}

/// An ingredient is usually a string, but can be a PropertyValue.
fn ingredient(value: &Value) -> Option<String> {
    let Value::Object(object) = value else {
        return text(value);
    };
    let field = |keys: &[&str]| keys.iter().find_map(|key| text(object.get(*key)?));
    let parts = [
        field(&["value"]),
        field(&["unitText", "unitCode"]),
        field(&["name", "text"]),
    ];
    let text = parts.into_iter().flatten().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

fn instructions(schema: &SchemaOrg) -> Vec<String> {
    let mut steps = Vec::new();
    if let Some(value) = schema.get(&["recipeInstructions", "RecipeInstructions"]) {
        add_steps(value, &mut steps);
    }
    steps
}

fn add_steps(value: &Value, steps: &mut Vec<String>) {
    match value {
        Value::Array(values) => {
            for value in values {
                add_steps(value, steps);
            }
        }
        Value::String(text) => steps.extend(lines(text)),
        Value::Object(object) => add_howto_steps(object, steps),
        _ => {}
    }
}

/// A HowToStep, or a HowToSection or ItemList of them.
fn add_howto_steps(object: &Object, steps: &mut Vec<String>) {
    let field = |key| object.get(key).and_then(first).and_then(text);
    let name = field("name").or_else(|| field("Name"));
    let children = object
        .get("itemListElement")
        .or_else(|| object.get("steps"));
    let is_section = is_type(object, "HowToSection");
    // The name is often the start of the text, or all of it.
    let body = field("text").or_else(|| field("description"));
    let repeats = |name: &String| {
        body.as_ref()
            .is_some_and(|body| body.starts_with(name.trim_end_matches(['.', '…'])))
    };
    let before = steps.len();
    steps.extend(name.filter(|name| !repeats(name)));
    let titled = steps.len();
    match children {
        Some(children) => add_steps(children, steps),
        None => steps.extend(body),
    }
    // NYT Cooking has sections without any steps.
    if is_section && steps.len() == titled {
        steps.truncate(before);
    }
}

/// NYT Cooking's tips, as a final step since recipes don't have tips.
fn tips(html: &Html) -> Option<String> {
    static NEXT_DATA: LazyLock<Selector> = LazyLock::new(|| selector("script#__NEXT_DATA__"));
    let data: String = html.select(&NEXT_DATA).next()?.text().collect();
    let data: Value = serde_json::from_str(&data).ok().or_else(|| {
        let decoded = STANDARD.decode(data.trim()).ok()?;
        serde_json::from_slice(&decoded).ok()
    })?;
    let tips = data.pointer("/props/pageProps/recipe/tips")?.as_array()?;
    let tips: Vec<String> = tips
        .iter()
        .filter_map(|tip| htmd::convert(tip.as_str()?).ok())
        .map(|tip| tip.trim().replace('\0', ""))
        .filter(|tip| !tip.is_empty())
        .collect();
    (!tips.is_empty()).then(|| format!("**Tips**\n{}", tips.join("\n\n")))
}

fn canonical_url(html: &Html, url: &Url) -> String {
    static LINK: LazyLock<Selector> =
        LazyLock::new(|| selector(r#"link[rel~="canonical" i][href]"#));
    html.select(&LINK)
        .next()
        .and_then(|link| join_http(url, link.attr("href")?))
        .unwrap_or_else(|| url.clone())
        .into()
}

fn join_http(base: &Url, url: &str) -> Option<Url> {
    let url = base.join(url.trim()).ok()?;
    matches!(url.scheme(), "http" | "https").then_some(url)
}

/// og:image is usually the best, but some sites have a small one.
fn image_urls(html: &Html, schema: &SchemaOrg, url: &Url) -> Vec<Url> {
    let mut found: Vec<String> = meta(html, "og:image").into_iter().collect();
    if let Some(image) = schema.get(&["image"]) {
        add_images(image, &mut found);
    }
    let mut urls = Vec::new();
    for image in found {
        if let Some(image) = join_http(url, &image)
            && !urls.contains(&image)
        {
            urls.push(image);
        }
    }
    urls
}

fn add_images(value: &Value, urls: &mut Vec<String>) {
    match value {
        Value::Array(values) => {
            for value in values {
                add_images(value, urls);
            }
        }
        Value::Object(image) => {
            if let Some(url) = ["url", "contentUrl"].iter().find_map(|key| image.get(*key)) {
                add_images(url, urls);
            }
        }
        Value::String(url) => urls.push(url.clone()),
        _ => {}
    }
}

/// Selectors for a group's heading and ingredients: the popular WordPress
/// recipe plugins, then individual sites.
const GROUP_SELECTORS: [(&str, &str); 8] = [
    // WP Recipe Maker
    (
        ".wprm-recipe-ingredient-group .wprm-recipe-group-name",
        ".wprm-recipe-ingredient",
    ),
    // Tasty Recipes
    (
        ".tasty-recipes-ingredients h4, .tasty-recipes-ingredients p strong",
        ".tasty-recipes-ingredients li",
    ),
    (
        ".tasty-recipes-ingredients-body h4, .tasty-recipes-ingredients-body p strong",
        ".tasty-recipes-ingredients-body li",
    ),
    // Mediavine Create
    (".mv-create-ingredients h4", ".mv-create-ingredients li"),
    // NYT Cooking, whose class names end in random characters
    (
        "h3[class*='ingredientgroup_name']",
        "li[class*='ingredient_ingredient']",
    ),
    // Hearst: Delish, The Pioneer Woman
    (".ingredients-body h3", ".ingredient-lists li"),
    // BBC Good Food
    ("h3.ingredients-list__heading", "li.ingredients-list__item"),
    // Once Upon a Chef
    (".ingredients h4", ".ingredients li.ingredient"),
];

/// Groups the ingredients by the headings on the page, if it's one of the
/// layouts we know and has the same number of ingredients.
fn ingredient_groups(html: &Html, ingredients: Vec<String>) -> Vec<IngredientGroup> {
    static SELECTORS: LazyLock<Vec<(Selector, Selector, Selector)>> = LazyLock::new(|| {
        GROUP_SELECTORS
            .iter()
            .map(|(heading, item)| {
                let both = selector(&format!("{heading}, {item}"));
                (selector(heading), selector(item), both)
            })
            .collect()
    });
    if ingredients.is_empty() {
        return Vec::new();
    }
    let layout = SELECTORS.iter().find(|(heading, item, _)| {
        html.select(heading).next().is_some() && html.select(item).count() == ingredients.len()
    });
    let mut groups = vec![IngredientGroup {
        name: None,
        ingredients: Vec::new(),
    }];
    let Some((heading, _, both)) = layout else {
        groups[0].ingredients = ingredients;
        return groups;
    };
    // The page can list them in a different order, so each one goes to the
    // most similar text rather than the same position.
    let mut remaining = ingredients;
    for element in html.select(both) {
        let text: String = element.text().collect();
        let text = clean(&text).unwrap_or_default();
        if heading.matches(&element) {
            groups.push(IngredientGroup {
                name: Some(text).filter(|name| !name.is_empty()),
                ingredients: Vec::new(),
            });
        } else if let (Some(group), Some(ingredient)) =
            (groups.last_mut(), take_most_similar(&mut remaining, &text))
        {
            group.ingredients.push(ingredient);
        }
    }
    groups.retain(|group| !group.ingredients.is_empty());
    groups
}

fn take_most_similar(ingredients: &mut Vec<String>, text: &str) -> Option<String> {
    let target = bigrams(text);
    let mut best: Option<(usize, f64)> = None;
    for (i, ingredient) in ingredients.iter().enumerate() {
        let score = similarity(&target, &bigrams(ingredient));
        if best.is_none_or(|(_, best)| score > best) {
            best = Some((i, score));
        }
    }
    best.map(|(i, _)| ingredients.remove(i))
}

fn bigrams(text: &str) -> Vec<(char, char)> {
    let text = unicode_fractions_to_ascii(text);
    let mut bigrams: Vec<_> = text.chars().zip(text.chars().skip(1)).collect();
    bigrams.sort_unstable();
    bigrams.dedup();
    bigrams
}

/// The Dice coefficient: 1 when they have the same pairs of characters, 0 when
/// they have none in common.
fn similarity(a: &[(char, char)], b: &[(char, char)]) -> f64 {
    let shared = a
        .iter()
        .filter(|pair| b.binary_search(pair).is_ok())
        .count();
    2.0 * shared as f64 / (a.len() + b.len()).max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_text() {
        for (text, expected) in [
            ("Mix <b>well</b>, th<i>e</i>n bake", "Mix well, then bake"),
            ("Mix.<br>Bake.<br/>Eat.", "Mix. Bake. Eat."),
            ("<p>Mix.</p><p>Bake.</p>Eat.", "Mix. Bake. Eat."),
            ("<ul><li>salt</li><li>oil</li></ul>", "salt oil"),
            ("1 cup &lt;b&gt;flour&lt;/b&gt;", "1 cup flour"),
            ("salt &amp;amp; pepper", "salt & pepper"),
            ("under < 165F or over > 150F", "under < 165F or over > 150F"),
            (r#"<a title="a > b">link</a> text"#, "link text"),
            ("  a\u{a0}\n b\0 ", "a b"),
        ] {
            assert_eq!(clean(text).as_deref(), Some(expected), "{text}");
        }
        assert_eq!(clean("<p> </p>"), None);
    }

    #[test]
    fn splits_lines() {
        for text in [
            "Mix <b>well</b>.\nBake.",
            "Mix <b>well</b>.<br>Bake.",
            "<p>Mix <b>well</b>.</p>\n<p>Bake.</p>",
            "<div>Mix well.</div>Bake.",
            "&lt;li&gt;Mix well.&lt;/li&gt;&lt;li&gt;Bake.&lt;/li&gt;",
        ] {
            assert_eq!(lines(text), ["Mix well.", "Bake."], "{text}");
        }
    }
}
