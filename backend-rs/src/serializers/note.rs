//! `serialize_note`: a note with its attachments and reactions, as shown in
//! a recipe's timeline and in a user's comments.

use chrono::{DateTime, Utc};
use cornucopia::queries::note::{
    Note as NoteRow, NoteReaction, NoteUpload, note, note_reactions, note_uploads,
};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::db::{Db, from_db};
use crate::error::ApiError;
use crate::serializers::user::PublicUser;
use crate::urls::public_url;

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum NoteType {
    Note,
}

#[derive(Serialize, ToSchema)]
pub(crate) struct Note {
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

#[derive(Clone, Copy, Serialize, Deserialize, ToSchema)]
pub(crate) enum Emoji {
    #[serde(rename = "❤️")]
    Heart,
    #[serde(rename = "😆")]
    Laughing,
    #[serde(rename = "🤮")]
    Vomiting,
}

/// `serialize_reactions`
#[derive(Serialize, ToSchema)]
pub(crate) struct Reaction {
    id: String,
    r#type: Emoji,
    note_id: i32,
    user: PublicUser,
    created: DateTime<Utc>,
}

impl Emoji {
    /// The `emoji` column's value.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Emoji::Heart => "❤️",
            Emoji::Laughing => "😆",
            Emoji::Vomiting => "🤮",
        }
    }
}

impl Reaction {
    pub(crate) fn from_row(storage_url: &Url, reaction: NoteReaction) -> Result<Self, ApiError> {
        Ok(Reaction {
            id: reaction.id.to_string(),
            r#type: from_db(&reaction.emoji)?,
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
    }
}

impl Note {
    /// `serialize_note` for one note.
    pub(crate) async fn load(
        db: &Db,
        storage_url: &Url,
        note_id: i32,
        primary_image_id: Option<i32>,
    ) -> Result<Self, ApiError> {
        let row = note().bind(db, &note_id).one().await?;
        let mut notes = Self::load_all(db, storage_url, vec![row], primary_image_id).await?;
        notes
            .pop()
            .ok_or_else(|| ApiError::internal("note went missing"))
    }

    /// `serialize_note` for each of `notes`, in order, with their uploads
    /// and reactions. An attachment is primary when it's `primary_image_id`.
    pub(crate) async fn load_all(
        db: &Db,
        storage_url: &Url,
        notes: Vec<NoteRow>,
        primary_image_id: Option<i32>,
    ) -> Result<Vec<Self>, ApiError> {
        if notes.is_empty() {
            return Ok(Vec::new());
        }
        let note_ids: Vec<i32> = notes.iter().map(|note| note.id).collect();
        let (upload_rows, reaction_rows) = tokio::try_join!(
            async { note_uploads().bind(db, &note_ids).all().await },
            async { note_reactions().bind(db, &note_ids).all().await },
        )?;
        let mut uploads: FxHashMap<i32, Vec<NoteUpload>> = FxHashMap::default();
        for upload in upload_rows {
            uploads.entry(upload.note_id).or_default().push(upload);
        }
        let mut reactions: FxHashMap<i32, Vec<NoteReaction>> = FxHashMap::default();
        for reaction in reaction_rows {
            reactions
                .entry(reaction.note_id)
                .or_default()
                .push(reaction);
        }
        notes
            .into_iter()
            .map(|note| {
                let note_uploads = uploads.remove(&note.id).unwrap_or_default();
                let note_reactions = reactions.remove(&note.id).unwrap_or_default();
                Self::from_rows(
                    storage_url,
                    note,
                    note_uploads,
                    note_reactions,
                    primary_image_id,
                )
            })
            .collect()
    }

    fn from_rows(
        storage_url: &Url,
        note: NoteRow,
        uploads: Vec<NoteUpload>,
        reactions: Vec<NoteReaction>,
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
                .map(|reaction| Reaction::from_row(storage_url, reaction))
                .collect::<Result<_, ApiError>>()?,
            r#type: NoteType::Note,
        })
    }
}
