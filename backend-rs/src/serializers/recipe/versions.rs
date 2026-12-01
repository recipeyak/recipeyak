//! The recipe's previous `versions`, ported from `_get_versions`.

use cornucopia::queries::versioning::recipe_versions;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::ApiError;
use crate::urls::{avatar_url, public_url};

#[derive(Serialize, ToSchema)]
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

#[derive(Serialize, ToSchema)]
struct RecipeVersionActor {
    id: i32,
    name: String,
    avatar_url: String,
}

#[derive(Serialize, ToSchema)]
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

/// A version as the `recipe_versions` query builds it in JSON, with the keys
/// its URLs are made from.
#[derive(Deserialize)]
struct VersionRow {
    id: i32,
    created_at: String,
    actor: Option<ActorRow>,
    name: String,
    author: Option<String>,
    source: Option<String>,
    time: Option<String>,
    servings: Option<String>,
    archived_at: Option<String>,
    tags: Option<Vec<String>>,
    primary_image: Option<PrimaryImageRow>,
    ingredients: Vec<IngredientOrSectionVersion>,
    steps: Vec<StepVersion>,
}

#[derive(Deserialize)]
struct ActorRow {
    id: i32,
    name: String,
    email: String,
    profile_key: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrimaryImageRow {
    id: i32,
    key: String,
    background_url: Option<String>,
}

impl VersionRow {
    /// Django builds these URLs without escaping the key, which breaks for
    /// names with `#` or `%`; these escape it like every other image URL.
    fn into_version(self, storage_url: &Url) -> RecipeVersion {
        RecipeVersion {
            id: self.id,
            created_at: self.created_at,
            actor: self.actor.map(|actor| RecipeVersionActor {
                id: actor.id,
                name: actor.name,
                avatar_url: avatar_url(storage_url, &actor.email, actor.profile_key.as_deref()),
            }),
            name: self.name,
            author: self.author,
            source: self.source,
            time: self.time,
            servings: self.servings,
            archived_at: self.archived_at,
            tags: self.tags,
            primary_image: self.primary_image.map(|image| VersionPrimaryImage {
                id: image.id,
                url: public_url(storage_url, &image.key),
                background_url: image.background_url,
            }),
            ingredients: self.ingredients,
            steps: self.steps,
        }
    }
}

/// Newest first.
pub(super) async fn load(
    db: &Db,
    storage_url: &Url,
    recipe_id: i32,
) -> Result<Vec<RecipeVersion>, ApiError> {
    recipe_versions()
        .bind(db, &recipe_id)
        .all()
        .await?
        .iter()
        .map(|version| {
            let row: VersionRow = serde_json::from_str(version)?;
            Ok(row.into_version(storage_url))
        })
        .collect()
}
