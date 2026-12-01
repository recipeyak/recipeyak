//! The recipe's `timelineItems`: its notes, then its events, ported from
//! `serialize_timeline_items`.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use cornucopia::queries::recipe::{
    RecipeDetail, RecipeNote, RecipeNoteReaction, RecipeNoteUpload, RecipeTimelineEvent,
    recipe_note_reactions, recipe_note_uploads, recipe_notes, recipe_timeline_events,
};
use serde::Serialize;
use url::Url;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::ApiError;
use crate::urls::{avatar_url, public_url};

#[derive(Serialize, ToSchema)]
#[serde(untagged)]
pub(super) enum TimelineItem {
    Note(Note),
    Event(TimelineEvent),
}

#[derive(Serialize, ToSchema)]
struct PublicUser {
    id: i32,
    name: String,
    email: String,
    avatar_url: String,
}

impl PublicUser {
    /// `serialize_public_user`
    fn new(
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
pub(super) struct Note {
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
struct NoteAttachment {
    id: String,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
    content_type: String,
    is_primary: bool,
    r#type: AttachmentType,
}

#[derive(Serialize, ToSchema)]
enum Emoji {
    #[serde(rename = "❤️")]
    Heart,
    #[serde(rename = "😆")]
    Laughing,
    #[serde(rename = "🤮")]
    Vomiting,
}

#[derive(Serialize, ToSchema)]
struct Reaction {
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
pub(super) struct TimelineEvent {
    id: i32,
    r#type: EventType,
    action: EventAction,
    #[schema(required)]
    created_by: Option<PublicUser>,
    is_scraped: bool,
    created: DateTime<Utc>,
}

/// `serialize_timeline_items`: notes newest first, then events newest first.
pub(super) async fn load(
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
        let event = TimelineEvent::from_row(storage_url, event, recipe.scrape_id.is_some())?;
        // IGNORED_TIMELINE_EVENTS
        if !matches!(
            event.action,
            EventAction::SetPrimaryImage | EventAction::RemovePrimaryImage
        ) {
            items.push(TimelineItem::Event(event));
        }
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
        // NOT NULL columns, only optional because of the LEFT JOIN.
        let created_by = event
            .created_by_id
            .zip(event.created_by_email)
            .map(|(id, email)| {
                PublicUser::new(
                    storage_url,
                    id,
                    event.created_by_name,
                    email,
                    event.created_by_profile_key.as_deref(),
                )
            });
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
