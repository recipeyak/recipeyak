use axum::extract::State;
use chrono::{DateTime, Utc};
use cornucopia::queries::activity::{ActivityEvent as ActivityEventRow, team_activity};
use cornucopia::queries::note::note_uploads;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use url::Url;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::{Db, from_db};
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::team::Team;
use crate::serializers::user::PublicUser;
use crate::urls::public_url;

#[derive(Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum ActivityAction {
    Created,
    Commented,
    Archived,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ActivityRecipeImage {
    id: i32,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ActivityRecipe {
    id: i32,
    name: String,
    #[schema(required)]
    author: Option<String>,
    #[schema(required)]
    archived_at: Option<DateTime<Utc>>,
    #[schema(required)]
    primary_image: Option<ActivityRecipeImage>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct ActivityAttachment {
    id: i32,
    url: String,
    #[schema(required)]
    background_url: Option<String>,
    content_type: String,
}

#[derive(Serialize, ToSchema)]
struct ActivityNote {
    id: i32,
    text: String,
    attachments: Vec<ActivityAttachment>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    id: String,
    action: ActivityAction,
    created: DateTime<Utc>,
    #[schema(required)]
    created_by: Option<PublicUser>,
    recipe: ActivityRecipe,
    #[schema(required)]
    note: Option<ActivityNote>,
}

impl ActivityEvent {
    fn from_row(
        storage_url: &Url,
        row: ActivityEventRow,
        attachments: &mut FxHashMap<i32, Vec<ActivityAttachment>>,
    ) -> Result<Self, ApiError> {
        Ok(Self {
            id: row.id,
            action: from_db(&row.action)?,
            created: row.created,
            created_by: row
                .created_by_id
                .zip(row.created_by_email)
                .map(|(id, email)| {
                    PublicUser::new(
                        storage_url,
                        id,
                        row.created_by_name,
                        email,
                        row.created_by_profile_key.as_deref(),
                    )
                }),
            recipe: ActivityRecipe {
                id: row.recipe_id,
                name: row.recipe_name,
                author: row.recipe_author,
                archived_at: row.archived_at,
                primary_image: row.image_id.zip(row.image_key).map(|(id, key)| {
                    ActivityRecipeImage {
                        id,
                        url: public_url(storage_url, &key),
                        background_url: row.image_background_url,
                    }
                }),
            },
            note: row
                .note_id
                .zip(row.note_text)
                .map(|(id, text)| ActivityNote {
                    id,
                    text,
                    attachments: attachments.remove(&id).unwrap_or_default(),
                }),
        })
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/activity/",
    operation_id = "ActivityList",
    responses((status = 200, description = "Successful response.", body = Vec<ActivityEvent>)),
)]
pub async fn list_view(
    State(state): State<AppState>,
    team: Team,
    db: Db,
) -> Result<Json<Vec<ActivityEvent>>, ApiError> {
    let storage_url = &state.config.storage_url;
    let rows = team_activity().bind(&db, &team.id).all().await?;
    let note_ids: Vec<i32> = rows.iter().filter_map(|row| row.note_id).collect();
    let mut attachments: FxHashMap<i32, Vec<ActivityAttachment>> = FxHashMap::default();
    if !note_ids.is_empty() {
        for upload in note_uploads().bind(&db, &note_ids).all().await? {
            attachments
                .entry(upload.note_id)
                .or_default()
                .push(ActivityAttachment {
                    id: upload.id,
                    url: public_url(storage_url, &upload.key),
                    background_url: upload.background_url,
                    content_type: upload.content_type,
                });
        }
    }
    let events = rows
        .into_iter()
        .map(|row| ActivityEvent::from_row(storage_url, row, &mut attachments))
        .collect::<Result<_, ApiError>>()?;
    Ok(Json(events))
}
