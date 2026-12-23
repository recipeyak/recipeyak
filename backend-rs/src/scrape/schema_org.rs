//! Finds a page's [schema.org Recipe](https://schema.org/Recipe), which
//! recipe sites include for search engines, as JSON-LD or microdata.

use std::sync::LazyLock;

use scraper::{ElementRef, Html, Selector};
use serde_json::{Map, Value};

use super::extract::selector;

pub type Object = Map<String, Value>;

pub struct SchemaOrg {
    pub recipe: Object,
    /// People that a recipe's author can refer to by `@id` or `url`.
    people: Vec<Object>,
}

impl SchemaOrg {
    pub fn find(html: &Html) -> Option<Self> {
        let mut recipes = Vec::new();
        let mut people = Vec::new();
        for item in json_ld(html).into_iter().chain(microdata(html)) {
            collect(item, &mut recipes, &mut people);
        }
        let mut recipes = recipes.into_iter();
        let mut recipe = recipes.next()?;
        // Some pages describe the same recipe more than once, each with
        // different fields.
        for other in recipes {
            let same = ["@id", "name"]
                .iter()
                .any(|key| other.get(*key).is_some_and(|v| recipe.get(*key) == Some(v)));
            if same {
                for (key, value) in other {
                    recipe.entry(key).or_insert(value);
                }
            }
        }
        Some(Self { recipe, people })
    }

    /// The first of these fields with a value.
    pub fn get(&self, keys: &[&str]) -> Option<&Value> {
        keys.iter()
            .filter_map(|key| self.recipe.get(*key))
            .find(|value| !is_empty(value))
    }

    pub fn author(&self) -> Option<&str> {
        let author = first(self.get(&["author", "Author"])?)?;
        let Value::Object(author) = author else {
            return author.as_str();
        };
        let reference = author.get("@id").or_else(|| author.get("url"));
        let person = reference.and_then(|id| {
            self.people
                .iter()
                .find(|person| person.get("@id") == Some(id) || person.get("url") == Some(id))
        });
        [Some(author), person]
            .into_iter()
            .flatten()
            .find_map(|person| first(person.get("name")?)?.as_str())
    }
}

/// The value, or the first one if it's a list.
pub fn first(value: &Value) -> Option<&Value> {
    match value {
        Value::Array(values) => values.first(),
        value => Some(value),
    }
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.trim().is_empty(),
        Value::Array(values) => values.is_empty(),
        Value::Object(object) => object.is_empty(),
        Value::Bool(_) | Value::Number(_) => false,
    }
}

/// Whether the object's `@type` is or includes `name`.
pub fn is_type(object: &Object, name: &str) -> bool {
    let matches = |value: &Value| {
        value.as_str().is_some_and(|value| {
            let value = value.rsplit(['/', ':']).next().unwrap_or_default();
            value.eq_ignore_ascii_case(name)
        })
    };
    match object.get("@type") {
        Some(Value::Array(types)) => types.iter().any(matches),
        Some(value) => matches(value),
        None => false,
    }
}

/// Collects the recipes and people that are the item itself, in its `@graph`,
/// or the `mainEntity` of a page. Recipes anywhere else are usually links to
/// other pages.
fn collect(item: Value, recipes: &mut Vec<Object>, people: &mut Vec<Object>) {
    match item {
        Value::Array(items) => {
            for item in items {
                collect(item, recipes, people);
            }
        }
        Value::Object(mut object) => {
            if is_type(&object, "Recipe") {
                recipes.push(object);
                return;
            }
            for key in ["@graph", "mainEntity"] {
                if let Some(value) = object.remove(key) {
                    collect(value, recipes, people);
                }
            }
            if is_type(&object, "Person") {
                people.push(object);
            }
        }
        _ => {}
    }
}

fn json_ld(html: &Html) -> Vec<Value> {
    static SCRIPTS: LazyLock<Selector> =
        LazyLock::new(|| selector(r#"script[type="application/ld+json" i]"#));
    html.select(&SCRIPTS)
        .filter_map(|script| {
            let text: String = script.text().collect();
            serde_json::from_str(&text)
                .or_else(|_| serde_json::from_str(&repair_json(&text)))
                .ok()
        })
        .collect()
}

/// Fixes mistakes that are common in JSON-LD: line breaks in strings, trailing
/// commas, and comments.
fn repair_json(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut chars = text.char_indices();
    let mut in_string = false;
    // Skips the rest of a comment starting at `i`, which ends with `end`.
    let skip = |i: usize, end: &str| {
        text[i..]
            .find(end)
            .map_or(text.len(), |n| i + n + end.len())
    };
    let mut skip_to = 0;
    while let Some((i, c)) = chars.next() {
        if i < skip_to {
            continue;
        }
        if in_string {
            match c {
                '\\' => {
                    output.push(c);
                    if let Some((_, escaped)) = chars.next() {
                        output.push(escaped);
                    }
                }
                '\n' => output.push_str("\\n"),
                c if c.is_control() => output.push(' '),
                c => {
                    in_string = c != '"';
                    output.push(c);
                }
            }
            continue;
        }
        let rest = &text[i..];
        if rest.starts_with("/*") {
            skip_to = skip(i, "*/");
        } else if rest.starts_with("//") {
            skip_to = skip(i, "\n");
        } else if rest.starts_with("<!--") {
            skip_to = i + "<!--".len();
        } else if rest.starts_with("-->") {
            skip_to = i + "-->".len();
        } else {
            if matches!(c, '}' | ']') && output.trim_end().ends_with(',') {
                output.truncate(output.trim_end().len() - 1);
            }
            in_string = c == '"';
            output.push(c);
        }
    }
    output
}

/// Top level microdata items, in the same shape as JSON-LD.
fn microdata(html: &Html) -> Vec<Value> {
    static ITEMS: LazyLock<Selector> =
        LazyLock::new(|| selector("[itemscope][itemtype]:not([itemprop])"));
    html.select(&ITEMS).map(microdata_item).collect()
}

fn microdata_item(element: ElementRef) -> Value {
    let mut object = Object::new();
    if let Some(itemtype) = element.attr("itemtype") {
        object.insert("@type".into(), itemtype.trim().into());
    }
    for child in element.child_elements() {
        microdata_props(child, &mut object);
    }
    Value::Object(object)
}

fn microdata_props(element: ElementRef, object: &mut Object) {
    let is_item = element.attr("itemscope").is_some();
    if let Some(props) = element.attr("itemprop") {
        let value = if is_item {
            microdata_item(element)
        } else {
            microdata_value(element).into()
        };
        for prop in props.split_whitespace() {
            match object.get_mut(prop) {
                Some(Value::Array(values)) => values.push(value.clone()),
                Some(existing) => {
                    *existing = Value::Array(vec![existing.take(), value.clone()]);
                }
                None => {
                    object.insert(prop.into(), value.clone());
                }
            }
        }
    }
    if !is_item {
        for child in element.child_elements() {
            microdata_props(child, object);
        }
    }
}

fn microdata_value(element: ElementRef) -> String {
    let attr = match element.value().name() {
        "a" | "area" | "link" => "href",
        "img" | "audio" | "video" | "source" | "iframe" | "embed" => "src",
        "time" => "datetime",
        "data" | "meter" => "value",
        _ => "content",
    };
    element
        .attr(attr)
        // Keeps the markup, which splits instructions into steps.
        .map_or_else(|| element.inner_html(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn find(html: &str) -> Option<SchemaOrg> {
        SchemaOrg::find(&Html::parse_document(html))
    }

    #[test]
    fn finds_recipe_in_graph() {
        let schema = find(
            r##"<script type="application/ld+json">{"@context": "https://schema.org", "@graph": [
                {"@type": "WebPage", "name": "Page"},
                {"@type": "Person", "@id": "#ann", "name": "Ann"},
                {"@type": ["Recipe", "NewsArticle"], "name": "Soup", "author": {"@id": "#ann"}}
            ]}</script>"##,
        )
        .unwrap();
        assert_eq!(schema.recipe["name"], "Soup");
        assert_eq!(schema.author(), Some("Ann"));
    }

    #[test]
    fn combines_descriptions_of_the_same_recipe() {
        let schema = find(
            r#"<script type="application/ld+json">[
                {"@type": "Recipe", "name": "Soup", "recipeYield": "4"},
                {"@type": "Recipe", "name": "Soup", "recipeYield": "6", "totalTime": "PT5M"},
                {"@type": "Recipe", "name": "Bread", "cookTime": "PT9M"}
            ]</script>"#,
        )
        .unwrap();
        assert_eq!(
            Value::Object(schema.recipe),
            json!({"@type": "Recipe", "name": "Soup", "recipeYield": "4", "totalTime": "PT5M"})
        );
    }

    #[test]
    fn ignores_pages_without_a_recipe() {
        assert!(find("<p>hello</p>").is_none());
        assert!(
            find(r#"<script type="application/ld+json">{"@type": "Article"}</script>"#).is_none()
        );
    }

    #[test]
    fn repairs_invalid_json() {
        let text = "<!-- // a comment\n{\"url\": \"https://a.test/*b\", /* c */ \"text\": \"a \\\"b\\\"\nc\", \"list\": [1, 2, ],\n} -->";
        let value: Value = serde_json::from_str(&repair_json(text)).unwrap();
        assert_eq!(
            value,
            json!({"url": "https://a.test/*b", "text": "a \"b\"\nc", "list": [1, 2]})
        );
    }

    #[test]
    fn reads_microdata() {
        let schema = find(
            r#"<div itemscope itemtype="http://schema.org/Recipe">
                <h1 itemprop="name">Soup</h1>
                <div><span itemprop="author" itemscope itemtype="http://schema.org/Person">
                    <a itemprop="name">Ann</a>
                </span></div>
                <time itemprop="totalTime" datetime="PT5M">5 minutes</time>
                <li itemprop="recipeIngredient">1 onion</li>
                <li itemprop="recipeIngredient">2 carrots</li>
            </div>"#,
        )
        .unwrap();
        assert_eq!(schema.recipe["name"], "Soup");
        assert_eq!(schema.recipe["totalTime"], "PT5M");
        assert_eq!(
            schema.recipe["recipeIngredient"],
            json!(["1 onion", "2 carrots"])
        );
    }
}
