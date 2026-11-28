//! The recipe response, ported from `recipeyak.api.serializers.recipe`.

use std::collections::HashMap;

use chrono::{DateTime, Days, NaiveDate, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::recipe::{
    RecipeDetail, RecipeDetailParams, RecipeIsFavoriteParams, RecipeNote, RecipeNoteReaction,
    RecipeNoteUpload, RecipeRecentSchedulesParams, RecipeTimelineEvent, RecipeVersionsParams,
    recipe_detail, recipe_ingredients, recipe_is_favorite, recipe_note_reactions,
    recipe_note_uploads, recipe_notes, recipe_recent_schedules, recipe_sections, recipe_steps,
    recipe_timeline_events, recipe_versions,
};
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::urls::{avatar_url, public_url};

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

#[derive(Serialize, ToSchema)]
pub struct Ingredient {
    /// Unique ID of the Ingredient.
    pub id: i32,
    /// The quantity of the Ingredient.
    pub quantity: String,
    /// The name of the Ingredient.
    pub name: String,
    /// The description of the Ingredient.
    pub description: String,
    /// The position of the Ingredient in the Recipe.
    pub position: String,
    /// Whether the Ingredient is optional for the Recipe.
    pub optional: bool,
}

#[derive(Serialize, ToSchema)]
pub struct Step {
    pub id: i32,
    pub text: String,
    pub position: String,
}

#[derive(Serialize, ToSchema)]
pub struct Section {
    pub id: i32,
    pub title: String,
    pub position: String,
}

#[derive(Serialize, ToSchema)]
struct RecentSchedule {
    id: i32,
    on: NaiveDate,
}

#[derive(Serialize, ToSchema)]
#[serde(untagged)]
enum TimelineItem {
    Note(Note),
    Event(TimelineEvent),
}

#[derive(Serialize, ToSchema)]
pub struct PublicUser {
    id: i32,
    name: String,
    email: String,
    avatar_url: String,
}

impl PublicUser {
    /// `serialize_public_user`
    pub fn new(
        storage_url: &Url,
        id: i32,
        name: Option<String>,
        email: String,
        profile_upload_key: Option<&str>,
    ) -> Self {
        Self {
            id,
            avatar_url: avatar_url(storage_url, &email, profile_upload_key),
            name: name
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| email.clone()),
            email,
        }
    }
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum NoteType {
    Note,
}

#[derive(Serialize, ToSchema)]
pub struct Note {
    id: String,
    text: String,
    created_by: PublicUser,
    created: DateTime<Utc>,
    modified: DateTime<Utc>,
    attachments: Vec<NoteAttachment>,
    reactions: Vec<Reaction>,
    r#type: NoteType,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum AttachmentType {
    Upload,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct NoteAttachment {
    id: String,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
    content_type: String,
    is_primary: bool,
    r#type: AttachmentType,
}

#[derive(Serialize, ToSchema)]
pub enum Emoji {
    #[serde(rename = "❤️")]
    Heart,
    #[serde(rename = "😆")]
    Laughing,
    #[serde(rename = "🤮")]
    Vomiting,
}

#[derive(Serialize, ToSchema)]
pub struct Reaction {
    id: String,
    r#type: Emoji,
    note_id: i32,
    user: PublicUser,
    created: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum EventType {
    Recipe,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum EventAction {
    Created,
    Archived,
    Unarchived,
    Deleted,
    Scheduled,
    RemovePrimaryImage,
    SetPrimaryImage,
}

#[derive(Serialize, ToSchema)]
struct TimelineEvent {
    id: i32,
    r#type: EventType,
    action: EventAction,
    #[schema(required)]
    created_by: Option<PublicUser>,
    is_scraped: bool,
    created: DateTime<Utc>,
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

/// Built as JSON by the `recipe_versions` query, so it's deserialized here
/// rather than mapped from columns.
#[derive(Serialize, Deserialize, ToSchema)]
struct RecipeVersion {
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
        let steps = recipe_steps()
            .bind(db, &recipe.id)
            .map(|row| Step {
                id: row.id,
                text: row.text.into(),
                position: row.position.into(),
            })
            .all()
            .await?;
        let sections = recipe_sections()
            .bind(db, &recipe.id)
            .map(|row| Section {
                id: row.id,
                title: row.title.into(),
                position: row.position.into(),
            })
            .all()
            .await?;

        // serialize_recent_schedules
        let today = Utc::now().date_naive();
        let three_weeks = Days::new(21);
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

        let timeline_items = timeline_items(db, storage_url, &recipe).await?;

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

        let versions = recipe_versions()
            .params(
                db,
                &RecipeVersionsParams {
                    storage_url: &versions_url_prefix(storage_url),
                    recipe_id: recipe.id,
                },
            )
            .all()
            .await?
            .iter()
            .map(|version| serde_json::from_str(version))
            .collect::<Result<_, _>>()?;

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

/// `_get_versions` builds URLs by appending the key to this, without escaping
/// it like `public_url` does.
fn versions_url_prefix(storage_url: &Url) -> String {
    let url = storage_url.as_str();
    if url.ends_with('/') {
        url.to_owned()
    } else {
        format!("{url}/")
    }
}

/// `serialize_timeline_items`: notes newest first, then events newest first.
async fn timeline_items(
    db: &Db,
    storage_url: &Url,
    recipe: &RecipeDetail,
) -> Result<Vec<TimelineItem>, ApiError> {
    let notes = recipe_notes().bind(db, &recipe.id).all().await?;
    let mut uploads: HashMap<i32, Vec<RecipeNoteUpload>> = HashMap::new();
    for upload in recipe_note_uploads().bind(db, &recipe.id).all().await? {
        uploads.entry(upload.note_id).or_default().push(upload);
    }
    let mut reactions: HashMap<i32, Vec<RecipeNoteReaction>> = HashMap::new();
    for reaction in recipe_note_reactions().bind(db, &recipe.id).all().await? {
        reactions
            .entry(reaction.note_id)
            .or_default()
            .push(reaction);
    }
    let events = recipe_timeline_events().bind(db, &recipe.id).all().await?;

    let mut items = Vec::with_capacity(notes.len() + events.len());
    for note in notes {
        let attachments = uploads.remove(&note.id).unwrap_or_default();
        let reactions = reactions.remove(&note.id).unwrap_or_default();
        items.push(TimelineItem::Note(Note::from_rows(
            storage_url,
            note,
            attachments,
            reactions,
            recipe.image_id,
        )?));
    }
    for event in events {
        items.push(TimelineItem::Event(TimelineEvent::from_row(
            storage_url,
            event,
            recipe.scrape_id.is_some(),
        )?));
    }
    Ok(items)
}

impl Note {
    /// `serialize_note`
    fn from_rows(
        storage_url: &Url,
        note: RecipeNote,
        uploads: Vec<RecipeNoteUpload>,
        reactions: Vec<RecipeNoteReaction>,
        primary_image_id: Option<i32>,
    ) -> Result<Self, ApiError> {
        Ok(Self {
            id: note.id.to_string(),
            text: note.text,
            created_by: PublicUser::new(
                storage_url,
                note.created_by_id,
                note.created_by_name,
                note.created_by_email,
                note.created_by_profile_key.as_deref(),
            ),
            created: note.created,
            modified: note.modified,
            attachments: uploads
                .into_iter()
                .map(|upload| NoteAttachment {
                    id: upload.id.to_string(),
                    url: public_url(storage_url, &upload.key),
                    background_url: upload.background_url,
                    content_type: upload.content_type,
                    is_primary: Some(upload.id) == primary_image_id,
                    r#type: AttachmentType::Upload,
                })
                .collect(),
            reactions: reactions
                .into_iter()
                .map(|reaction| {
                    Ok(Reaction {
                        id: reaction.id.to_string(),
                        r#type: Emoji::parse(&reaction.emoji)?,
                        note_id: reaction.note_id,
                        user: PublicUser::new(
                            storage_url,
                            reaction.created_by_id,
                            reaction.created_by_name,
                            reaction.created_by_email,
                            reaction.created_by_profile_key.as_deref(),
                        ),
                        created: reaction.created,
                    })
                })
                .collect::<Result<_, ApiError>>()?,
            r#type: NoteType::Note,
        })
    }
}

impl Emoji {
    fn parse(emoji: &str) -> Result<Self, ApiError> {
        match emoji {
            "❤️" => Ok(Emoji::Heart),
            "😆" => Ok(Emoji::Laughing),
            "🤮" => Ok(Emoji::Vomiting),
            other => Err(ApiError::internal(format!("unknown reaction {other:?}"))),
        }
    }
}

impl TimelineEvent {
    /// `serialize_timeline_event`
    fn from_row(
        storage_url: &Url,
        event: RecipeTimelineEvent,
        is_scraped: bool,
    ) -> Result<Self, ApiError> {
        let action = match event.action.as_str() {
            "created" => EventAction::Created,
            "archived" => EventAction::Archived,
            "unarchived" => EventAction::Unarchived,
            "deleted" => EventAction::Deleted,
            "scheduled" => EventAction::Scheduled,
            "remove_primary_image" => EventAction::RemovePrimaryImage,
            "set_primary_image" => EventAction::SetPrimaryImage,
            other => {
                return Err(ApiError::internal(format!(
                    "unknown timeline event {other:?}"
                )));
            }
        };
        let created_by = match (event.created_by_id, event.created_by_email) {
            (Some(id), Some(email)) => Some(PublicUser::new(
                storage_url,
                id,
                event.created_by_name,
                email,
                event.created_by_profile_key.as_deref(),
            )),
            _ => None,
        };
        Ok(Self {
            id: event.id,
            r#type: EventType::Recipe,
            action,
            created_by,
            is_scraped,
            created: event.created,
        })
    }
}

/// `serialize_upload` for the recipe's primary image.
fn primary_image(storage_url: &Url, recipe: &RecipeDetail) -> Option<Upload> {
    let id = recipe.image_id?;
    let author = match (recipe.image_created_by_id, &recipe.image_recipe_source) {
        // added by scraper
        (None, Some(source)) if source.starts_with("http") => scraped_from(source),
        // added by user
        (Some(_), _) => recipe.image_created_by_name.clone(),
        _ => None,
    };
    Some(Upload {
        id: id.to_string(),
        url: public_url(storage_url, recipe.image_key.as_deref().unwrap_or_default()),
        background_url: recipe.image_background_url.clone(),
        content_type: recipe.image_content_type.clone().unwrap_or_default(),
        author,
    })
}

/// `tldextract.extract(source).domain`, e.g. `nytimes` for
/// `https://cooking.nytimes.com/...`.
fn scraped_from(source: &str) -> Option<String> {
    let host = Url::parse(source).ok()?.host_str()?.to_owned();
    let Some(domain) = psl::domain(host.as_bytes()) else {
        // Not under a known suffix, like `localhost`, so it's all domain.
        return Some(host);
    };
    let name = &domain.as_bytes()[..domain.as_bytes().len() - domain.suffix().as_bytes().len()];
    let name = String::from_utf8_lossy(name);
    Some(name.trim_end_matches('.').rsplit('.').next()?.to_owned())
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
            ("http://example.com", Some("example")),
            ("http://localhost:8000/x", Some("localhost")),
            ("httpnotaurl", None),
        ];
        for (source, expected) in cases {
            assert_eq!(scraped_from(source).as_deref(), expected, "{source}");
        }
    }

    #[test]
    fn versions_url_prefix_has_trailing_slash() {
        let url = Url::parse("https://images-cdn.recipeyak.com").unwrap();
        assert_eq!(
            versions_url_prefix(&url),
            "https://images-cdn.recipeyak.com/"
        );
    }
}
