//! The recipe response, ported from `recipeyak.api.serializers.recipe`.
//! Its timeline and versions are in their own modules.

mod timeline;
mod versions;

use chrono::{DateTime, Days, NaiveDate, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::ingredient::Ingredient as IngredientRow;
use cornucopia::queries::recipe::{
    RecipeDetail, RecipeDetailParams, RecipeIsFavoriteParams, RecipeRecentSchedulesParams,
    recipe_detail, recipe_ingredients, recipe_is_favorite, recipe_recent_schedules,
    recipe_schedules, recipe_sections, recipe_steps,
};
use cornucopia::queries::section::Section as SectionRow;
use cornucopia::queries::step::Step as StepRow;
use serde::Serialize;
use url::Url;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::urls::public_url;

use self::timeline::TimelineItem;
use self::versions::RecipeVersion;

#[derive(Serialize, ToSchema)]
pub struct Recipe {
    /// Unique ID of the Recipe.
    id: i32,
    /// The name of the Recipe.
    name: String,
    /// The author of the Recipe.
    #[schema(required)]
    author: Option<String>,
    /// The source of the Recipe.
    #[schema(required)]
    source: Option<String>,
    /// The time duration to make the Recipe.
    #[schema(required)]
    time: Option<String>,
    /// The number of servings the Recipe yields.
    #[schema(required)]
    servings: Option<String>,
    /// The Ingredients of the Recipe.
    ingredients: Vec<Ingredient>,
    /// The Steps of the Recipe.
    steps: Vec<Step>,
    /// The ScheduledRecipes of the Recipe in the past 3 weeks, and the next 3 weeks.
    #[serde(rename = "recentSchedules")]
    recent_schedules: Vec<RecentSchedule>,
    /// All the ScheduledRecipes of the Recipe, newest first.
    schedules: Vec<RecentSchedule>,
    /// The Notes and TimelineEvents of the Recipe.
    #[serde(rename = "timelineItems")]
    timeline_items: Vec<TimelineItem>,
    /// The Sections of the Recipe.
    sections: Vec<Section>,
    /// The last modified time of the Recipe fields.
    modified: DateTime<Utc>,
    /// The creation time of the Recipe.
    created: DateTime<Utc>,
    /// When the Recipe was archived.
    #[schema(required)]
    archived_at: Option<DateTime<Utc>>,
    /// Whether the User has favorited the Recipe.
    user_favorite: bool,
    /// The tags of the Recipe.
    #[schema(required)]
    tags: Option<Vec<String>>,
    /// The primary image of the Recipe.
    #[serde(rename = "primaryImage")]
    #[schema(required)]
    primary_image: Option<Upload>,
    /// The previous versions of the Recipe.
    versions: Vec<RecipeVersion>,
}

/// `serialize_ingredient`
#[derive(Serialize, ToSchema)]
pub(crate) struct Ingredient {
    /// Unique ID of the Ingredient.
    id: i32,
    /// The quantity of the Ingredient.
    quantity: String,
    /// The name of the Ingredient.
    name: String,
    /// The description of the Ingredient.
    description: String,
    /// The position of the Ingredient in the Recipe.
    position: String,
    /// Whether the Ingredient is optional for the Recipe.
    optional: bool,
}

impl From<IngredientRow> for Ingredient {
    fn from(ingredient: IngredientRow) -> Self {
        Self {
            id: ingredient.id,
            quantity: ingredient.quantity,
            name: ingredient.name,
            description: ingredient.description,
            position: ingredient.position,
            optional: ingredient.optional,
        }
    }
}

/// `serialize_step`
#[derive(Serialize, ToSchema)]
pub(crate) struct Step {
    id: i32,
    text: String,
    position: String,
}

impl From<StepRow> for Step {
    fn from(step: StepRow) -> Self {
        Self {
            id: step.id,
            text: step.text,
            position: step.position,
        }
    }
}

/// `serialize_section`
#[derive(Serialize, ToSchema)]
pub(crate) struct Section {
    id: i32,
    title: String,
    position: String,
}

impl From<SectionRow> for Section {
    fn from(section: SectionRow) -> Self {
        Self {
            id: section.id,
            title: section.title,
            position: section.position,
        }
    }
}

#[derive(Serialize, ToSchema)]
struct RecentSchedule {
    id: i32,
    on: NaiveDate,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Upload {
    /// Unique ID of the Upload.
    id: String,
    /// The URL of the Upload.
    url: String,
    /// The background URL of the Upload for progressive loading.
    #[schema(required)]
    background_url: Option<String>,
    /// The content type of the Upload.
    content_type: String,
    /// Name of User who created the Upload.
    #[schema(required)]
    author: Option<String>,
}

impl Recipe {
    /// `filter_recipe_or_404` followed by `serialize_recipe`.
    pub async fn load(
        db: &Db,
        storage_url: &Url,
        user: &User,
        team_id: i32,
        recipe_id: i32,
    ) -> Result<Self, ApiError> {
        let recipe = recipe_detail()
            .params(
                db,
                &RecipeDetailParams {
                    id: recipe_id,
                    team_id,
                },
            )
            .opt()
            .await?
            .or_not_found()?;
        let calendar_id = user
            .pinned_calendar_id
            .ok_or_else(|| ApiError::internal("should always have a pinned calendar"))?;

        // serialize_recent_schedules
        let today = Utc::now().date_naive();
        let three_weeks = Days::new(21);

        let (
            ingredients,
            steps,
            sections,
            recent_schedules,
            schedules,
            timeline_items,
            user_favorite,
            versions,
        ) = tokio::try_join!(
            async {
                let ingredients = recipe_ingredients()
                    .bind(db, &recipe.id)
                    .map(|row| Ingredient {
                        id: row.id,
                        quantity: row.quantity.into(),
                        name: row.name.into(),
                        description: row.description.into(),
                        position: row.position.into(),
                        optional: row.optional,
                    })
                    .all()
                    .await?;
                Ok(ingredients)
            },
            async {
                let steps = recipe_steps()
                    .bind(db, &recipe.id)
                    .map(|row| Step {
                        id: row.id,
                        text: row.text.into(),
                        position: row.position.into(),
                    })
                    .all()
                    .await?;
                Ok(steps)
            },
            async {
                let sections = recipe_sections()
                    .bind(db, &recipe.id)
                    .map(|row| Section {
                        id: row.id,
                        title: row.title.into(),
                        position: row.position.into(),
                    })
                    .all()
                    .await?;
                Ok(sections)
            },
            async {
                let recent_schedules = recipe_recent_schedules()
                    .params(
                        db,
                        &RecipeRecentSchedulesParams {
                            recipe_id: recipe.id,
                            calendar_id,
                            start: today - three_weeks,
                            end: today + three_weeks,
                        },
                    )
                    .map(|row| RecentSchedule {
                        id: row.id,
                        on: row.on,
                    })
                    .all()
                    .await?;
                Ok(recent_schedules)
            },
            async {
                let schedules = recipe_schedules()
                    .bind(db, &recipe.id)
                    .map(|row| RecentSchedule {
                        id: row.id,
                        on: row.on,
                    })
                    .all()
                    .await?;
                Ok(schedules)
            },
            timeline::load(db, storage_url, &recipe),
            async {
                let user_favorite = recipe_is_favorite()
                    .params(
                        db,
                        &RecipeIsFavoriteParams {
                            recipe_id: recipe.id,
                            user_id: user.id,
                        },
                    )
                    .one()
                    .await?;
                Ok(user_favorite)
            },
            versions::load(db, storage_url, recipe.id),
        )?;

        let primary_image = primary_image(storage_url, &recipe);
        Ok(Self {
            id: recipe.id,
            name: recipe.name,
            author: recipe.author,
            source: recipe.source,
            time: recipe.time,
            servings: recipe.servings,
            ingredients,
            steps,
            recent_schedules,
            schedules,
            timeline_items,
            sections,
            modified: recipe.modified,
            created: recipe.created,
            archived_at: recipe.archived_at,
            user_favorite,
            tags: recipe.tags,
            primary_image,
            versions,
        })
    }
}

/// `serialize_upload` for the recipe's primary image.
fn primary_image(storage_url: &Url, recipe: &RecipeDetail) -> Option<Upload> {
    // NOT NULL columns, only optional because of the LEFT JOIN.
    let (Some(id), Some(key), Some(content_type)) = (
        recipe.image_id,
        recipe.image_key.as_deref(),
        recipe.image_content_type.clone(),
    ) else {
        return None;
    };
    let author = if recipe.image_created_by_id.is_some() {
        // added by a user, whose name may be unset
        recipe.image_created_by_name.clone()
    } else {
        // added by the scraper
        recipe
            .image_recipe_source
            .as_deref()
            .filter(|source| source.starts_with("http"))
            .and_then(scraped_from)
    };
    Some(Upload {
        id: id.to_string(),
        url: public_url(storage_url, key),
        background_url: recipe.image_background_url.clone(),
        content_type,
        author,
    })
}

/// `tldextract.extract(source).domain`, e.g. `nytimes` for
/// `https://cooking.nytimes.com/...`.
fn scraped_from(source: &str) -> Option<String> {
    let url = Url::parse(source).ok()?;
    let host = url.host_str()?;
    // The registrable domain is one label plus the public suffix, e.g.
    // `nytimes.com`. Without one, like `localhost`, it's all domain.
    let Some(domain) = psl::domain_str(host) else {
        return Some(host.to_owned());
    };
    let suffix = psl::suffix_str(domain)?;
    Some(domain.strip_suffix(suffix)?.strip_suffix('.')?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scraped_from_matches_tldextract() {
        let cases = [
            ("https://cooking.nytimes.com/recipes/1", Some("nytimes")),
            ("https://www.bbcgoodfood.com/recipes/x", Some("bbcgoodfood")),
            ("https://www.bbc.co.uk/food/recipes/x", Some("bbc")),
            ("https://a.b.example.com/x", Some("example")),
            ("http://example.com", Some("example")),
            ("http://localhost:8000/x", Some("localhost")),
            ("httpnotaurl", None),
        ];
        for (source, expected) in cases {
            assert_eq!(scraped_from(source).as_deref(), expected, "{source}");
        }
    }

    fn recipe_with_image(
        created_by_id: Option<i32>,
        created_by_name: Option<&str>,
        source: Option<&str>,
    ) -> RecipeDetail {
        RecipeDetail {
            id: 1,
            name: "Pancakes".into(),
            author: None,
            source: None,
            time: None,
            servings: None,
            created: Utc::now(),
            modified: Utc::now(),
            archived_at: None,
            tags: None,
            scrape_id: None,
            image_id: Some(2),
            image_key: Some("a.jpg".into()),
            image_background_url: None,
            image_content_type: Some("image/jpeg".into()),
            image_created_by_id: created_by_id,
            image_created_by_name: created_by_name.map(Into::into),
            image_recipe_source: source.map(Into::into),
        }
    }

    #[test]
    fn primary_image_author() {
        let storage_url = Url::parse("https://images.test").unwrap();
        let cases = [
            // uploaded by a user: their name, even with an http source
            (Some(3), Some("Bob"), Some("https://x.com"), Some("Bob")),
            // a user without a name gets no author, not their email
            (Some(3), None, None, None),
            // scraped: the site's name
            (
                None,
                None,
                Some("https://cooking.nytimes.com/1"),
                Some("nytimes"),
            ),
            // neither
            (None, None, Some("Grandma"), None),
            (None, None, None, None),
        ];
        for (created_by_id, name, source, expected) in cases {
            let recipe = recipe_with_image(created_by_id, name, source);
            let image = primary_image(&storage_url, &recipe).unwrap();
            assert_eq!(
                image.author.as_deref(),
                expected,
                "{created_by_id:?} {source:?}"
            );
        }
    }
}
