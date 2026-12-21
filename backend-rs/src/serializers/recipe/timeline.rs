//! The recipe's `timelineItems`: its notes, then its events, ported from
//! `serialize_timeline_items`.

use chrono::{DateTime, Utc};
use cornucopia::queries::note::recipe_notes;
use cornucopia::queries::recipe::{RecipeDetail, RecipeTimelineEvent, recipe_timeline_events};
use serde::Serialize;
use url::Url;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::ApiError;
use crate::serializers::note::Note;
use crate::serializers::user::PublicUser;

#[derive(Serialize, ToSchema)]
#[serde(untagged)]
pub(super) enum TimelineItem {
    Note(Note),
    Event(TimelineEvent),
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
    let notes = Note::load_all(db, storage_url, notes, recipe.image_id).await?;
    let events = recipe_timeline_events().bind(db, &recipe.id).all().await?;

    let mut items = Vec::with_capacity(notes.len() + events.len());
    items.extend(notes.into_iter().map(TimelineItem::Note));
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
