//! Extracting recipes from real pages. The fixtures are what Django's scraper
//! returned for the same pages.

use std::path::Path;

use recipeyak::scrape::extract::{ExtractedRecipe, extract_recipe};
use serde_json::{Value, json};

fn extract(html: &str) -> ExtractedRecipe {
    extract_recipe(html, &"https://example.com/soup".parse().unwrap()).unwrap()
}

/// A page with this as its schema.org data.
fn page(recipe: Value) -> String {
    let mut recipe = recipe;
    recipe["@type"] = "Recipe".into();
    format!(r#"<title>Soup</title><script type="application/ld+json">{recipe}</script>"#)
}

fn groups(recipe: &ExtractedRecipe) -> Value {
    recipe
        .ingredient_groups
        .iter()
        .map(|group| json!([group.name, group.ingredients]))
        .collect()
}

#[test]
fn matches_django() {
    for (name, url, image) in [
        (
            "1023609-chile-crisp-fettuccine-alfredo-with-spinach",
            "https://cooking.nytimes.com/recipes/",
            "https://static01.nyt.com/images/2022/11/02/dining/27korex-alfredo/26korex-alfredo-threeByTwoMediumAt2X.jpg",
        ),
        (
            "1025652-oven-smores",
            "https://cooking.nytimes.com/recipes/",
            "https://static01.nyt.com/images/2024/07/03/multimedia/03apperex1-smores-cgjl/MC-Shortcut-Oven-SMoresrex-cgjl-threeByTwoMediumAt2X.jpg",
        ),
        (
            "778602430-honey-mustard-chicken-pasta",
            "https://cooking.nytimes.com/recipes/",
            "https://static01.nyt.com/images/2026/05/13/multimedia/DP-Honey-Mustard-Chicken-Pasta-wqml/DP-Honey-Mustard-Chicken-Pasta-wqml-facebookJumbo.jpg",
        ),
        (
            "777654990-cheeseburger-sliders",
            "https://cooking.nytimes.com/recipes/",
            "https://static01.nyt.com/images/2026/05/07/multimedia/07FD-DUNZO-DINNERSREX2-GS-Cheeseburger-Sliders-1-lzwc/07FD-DUNZO-DINNERSREX2-GS-Cheeseburger-Sliders-1-lzwc-facebookJumbo.jpg",
        ),
        (
            "pressure-cooker-fast-and-easy-chicken-enchiladas-food-lab-recipe",
            "https://www.seriouseats.com/",
            "https://www.seriouseats.com/thmb/MEehZwvU0VrQiq6XNCsVqERrnig=/1500x0/filters:no_upscale():max_bytes(150000):strip_icc()/__opt__aboutcom__coeus__resources__content_migration__serious_eats__seriouseats.com__recipes__images__2015__04__20150416-pressure-cooke-chicken-enchiladas-recipe-28-6da39b7c0ff3429ab2d8e2ca927d8ba5.jpg",
        ),
    ] {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let html = root.join(format!(
            "../backend/recipeyak/scraper/test_data/{name}.html"
        ));
        let html = std::fs::read_to_string(html).unwrap();
        let expected = root.join(format!("tests/fixtures/scrape/{name}.json"));
        let expected: Value =
            serde_json::from_str(&std::fs::read_to_string(expected).unwrap()).unwrap();

        let recipe = extract_recipe(&html, &format!("{url}{name}").parse().unwrap()).unwrap();
        assert_eq!(recipe.image_urls[0].as_str(), image);
        let mut actual = serde_json::to_value(recipe).unwrap();
        actual.as_object_mut().unwrap().remove("image_urls");
        assert_eq!(actual, expected, "{name}");
    }
}

#[test]
fn reads_varied_schemas() {
    let recipe = extract(&page(json!({
        "name": "Mac &amp;amp; Cheese <b>Recipe</b>",
        "author": [{"@type": "Person", "name": "Ann"}, {"@type": "Person", "name": "Bob"}],
        "recipeYield": ["Serves 4", "4 servings"],
        "prepTime": "PT10M",
        "cookTime": "PT55M",
        "recipeIngredient": ["1 cup&nbsp;flour", "", null, {"@type": "PropertyValue", "value": 2, "unitText": "cups", "name": "milk"}],
        "recipeInstructions": "<ol><li>Mix.</li><li>Bake.</li></ol>",
        "image": [{"@type": "ImageObject", "url": "/a.jpg"}, "https://cdn.example.com/b.jpg"],
    })));
    assert_eq!(recipe.title, "Mac & Cheese Recipe");
    assert_eq!(recipe.author.as_deref(), Some("Ann"));
    assert_eq!(recipe.yields.as_deref(), Some("4"));
    assert_eq!(recipe.total_time.as_deref(), Some("1 hour, 5 mins"));
    assert_eq!(
        groups(&recipe),
        json!([[null, ["1 cup flour", "2 cups milk"]]])
    );
    assert_eq!(recipe.instructions, ["Mix.", "Bake."]);
    assert_eq!(
        recipe
            .image_urls
            .iter()
            .map(|url| url.as_str())
            .collect::<Vec<_>>(),
        ["https://example.com/a.jpg", "https://cdn.example.com/b.jpg"]
    );
    assert_eq!(recipe.canonical_url, "https://example.com/soup");
}

#[test]
fn reads_instruction_sections() {
    let recipe = extract(&page(json!({
        "name": "Soup",
        "recipeInstructions": [
            {"@type": "HowToSection", "name": "Broth", "itemListElement": [
                {"@type": "HowToStep", "name": "Boil the", "text": "Boil the water."},
                {"@type": "HowToStep", "name": "Season", "text": "Add salt."},
            ]},
            {"@type": "HowToSection", "name": "Empty"},
            {"@type": "HowToSection", "itemListElement": {"@type": "HowToStep", "text": "Serve."}},
        ],
    })));
    assert_eq!(
        recipe.instructions,
        ["Broth", "Boil the water.", "Season", "Add salt.", "Serve."]
    );
}

#[test]
fn groups_ingredients_by_headings() {
    let schema = page(json!({
        "name": "Pie",
        "recipeIngredient": ["1/2 cup butter", "2 cups flour", "6 apples"],
    }));
    let list = r#"
        <div class="wprm-recipe-ingredient-group">
            <h4 class="wprm-recipe-group-name">Crust</h4>
            <li class="wprm-recipe-ingredient">2 cups <a>flour</a></li>
            <li class="wprm-recipe-ingredient">½ cup butter</li>
        </div>
        <div class="wprm-recipe-ingredient-group">
            <h4 class="wprm-recipe-group-name">Filling</h4>
            <li class="wprm-recipe-ingredient">6 apples</li>
        </div>"#;
    assert_eq!(
        groups(&extract(&format!("{schema}{list}"))),
        json!([
            ["Crust", ["2 cups flour", "1/2 cup butter"]],
            ["Filling", ["6 apples"]]
        ])
    );
    // It's not the same list, so the headings can't be trusted.
    let extra = r#"<li class="wprm-recipe-ingredient">1 egg</li>"#;
    assert_eq!(
        groups(&extract(&format!("{schema}{list}{extra}"))),
        json!([[null, ["1/2 cup butter", "2 cups flour", "6 apples"]]])
    );
}

#[test]
fn ignores_canonical_urls_that_are_not_links() {
    let html = page(json!({"name": "Soup"}));
    for (href, expected) in [
        ("/soup/", "https://example.com/soup/"),
        ("javascript:alert(1)", "https://example.com/soup"),
    ] {
        let recipe = extract(&format!(r#"<link rel="canonical" href="{href}">{html}"#));
        assert_eq!(recipe.canonical_url, expected);
    }
}

#[test]
fn needs_a_recipe() {
    let url = "https://example.com/soup".parse().unwrap();
    assert_eq!(extract_recipe("<title>Hello</title>", &url), None);
}
