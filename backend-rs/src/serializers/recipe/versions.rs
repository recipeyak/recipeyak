//! The recipe's previous `versions`, ported from `_get_versions`.

use cornucopia::client::Params as _;
use cornucopia::queries::versioning::{RecipeVersionsParams, recipe_versions};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::ApiError;

/// Built as JSON by the `recipe_versions` query, so it's deserialized here
/// rather than mapped from columns.
#[derive(Serialize, Deserialize, ToSchema)]
pub(super) struct RecipeVersion {
    id: i32,
    created_at: String,
    #[schema(required)]
    actor: Option<RecipeVersionActor>,
    name: String,
    #[schema(required)]
    author: Option<String>,
    #[schema(required)]
    source: Option<String>,
    #[schema(required)]
    time: Option<String>,
    #[schema(required)]
    servings: Option<String>,
    #[schema(required)]
    archived_at: Option<String>,
    #[schema(required)]
    tags: Option<Vec<String>>,
    #[schema(required)]
    primary_image: Option<VersionPrimaryImage>,
    ingredients: Vec<IngredientOrSectionVersion>,
    steps: Vec<StepVersion>,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct RecipeVersionActor {
    id: i32,
    name: String,
    avatar_url: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct VersionPrimaryImage {
    id: i32,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(untagged)]
enum IngredientOrSectionVersion {
    Ingredient(IngredientVersion),
    Section(SectionVersion),
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum IngredientVersionType {
    Ingredient,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct IngredientVersion {
    #[schema(required)]
    id: Option<i32>,
    r#type: IngredientVersionType,
    description: String,
    quantity: String,
    name: String,
    position: String,
    optional: bool,
}

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum SectionVersionType {
    Section,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct SectionVersion {
    #[schema(required)]
    id: Option<i32>,
    r#type: SectionVersionType,
    title: String,
    position: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
struct StepVersion {
    #[schema(required)]
    id: Option<i32>,
    text: String,
    position: String,
}

/// Newest first.
pub(super) async fn load(
    db: &Db,
    storage_url: &Url,
    recipe_id: i32,
) -> Result<Vec<RecipeVersion>, ApiError> {
    let versions = recipe_versions()
        .params(
            db,
            &RecipeVersionsParams {
                // `Url` gives a bare host a `/` path, so this ends in `/`
                // and the query appends keys to it, unescaped like
                // `_get_versions`.
                storage_url: storage_url.as_str(),
                recipe_id,
            },
        )
        .all()
        .await?
        .iter()
        .map(|version| serde_json::from_str(version))
        .collect::<Result<_, _>>()?;
    Ok(versions)
}
