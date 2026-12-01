//! Port of `recipeyak.api.user_retrieve_by_id_view`: another user's profile,
//! with their stats and the last 3 months of activity in the teams the
//! viewer shares with them. Django's cover every team.
//!
//! GET /api/v1/user/{user_id}/

use axum::extract::State;
use chrono::{DateTime, NaiveDate, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::user::{
    UserActivityParams, UserStatsParams, user_activity, user_profile, user_stats,
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::routes::user::require_team_connection;
use crate::urls::avatar_url;

#[derive(Serialize, ToSchema)]
pub struct UserById {
    id: i32,
    // Always set, to the email when the user has no name.
    #[schema(required)]
    name: Option<String>,
    email: String,
    avatar_url: String,
    created: NaiveDate,
    stats: UserStats,
    activity: Vec<UserActivity>,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct UserStats {
    recipes_add: i64,
    recipes_archived: i64,
    scheduled: i64,
    comments: i64,
    photos: i64,
    primary_photos: i64,
}

#[derive(Serialize, ToSchema)]
struct UserActivity {
    recipe_id: i32,
    recipe_name: String,
    created_date: NaiveDate,
    created: DateTime<Utc>,
    // Only comments and photos on notes have one. Django uses -1 for the rest.
    #[schema(required)]
    note_id: Option<i32>,
    r#type: ActivityType,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum ActivityType {
    RecipeCreate,
    CommentCreate,
    RecipeArchived,
    RecipeScheduled,
    PhotoCreated,
    PrimaryPhotoCreated,
}

#[utoipa::path(
    get,
    path = "/api/v1/user/{user_id}/",
    operation_id = "UserRetrieveById",
    params(("user_id" = String, Path)),
    responses((status = 200, description = "Successful response.", body = UserById)),
)]
pub async fn retrieve_by_id_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
    Path(user_id): Path<i32>,
) -> Result<Json<UserById>, ApiError> {
    let profile = user_profile()
        .bind(&db, &user_id)
        .opt()
        .await?
        .or_not_found()?;
    require_team_connection(&db, user_id, user.id).await?;
    // Only what's in teams the viewer shares with the user.
    let stats = user_stats()
        .params(
            &db,
            &UserStatsParams {
                viewer_id: user.id,
                user_id,
            },
        )
        .one()
        .await?;
    let activity = user_activity()
        .params(
            &db,
            &UserActivityParams {
                viewer_id: user.id,
                user_id,
            },
        )
        .all()
        .await?
        .into_iter()
        .map(|row| {
            Ok(UserActivity {
                recipe_id: row.recipe_id,
                recipe_name: row.name,
                created_date: row.created_date,
                created: row.created,
                note_id: row.note_id,
                r#type: ActivityType::parse(&row.r#type)?,
            })
        })
        .collect::<Result<_, ApiError>>()?;

    Ok(Json(UserById {
        id: profile.id,
        avatar_url: avatar_url(
            &state.config.storage_url,
            &profile.email,
            profile.profile_key.as_deref(),
        ),
        name: Some(
            profile
                .name
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| profile.email.clone()),
        ),
        email: profile.email,
        created: profile.created,
        stats: UserStats {
            recipes_add: stats.recipes_added,
            recipes_archived: stats.recipes_archived,
            scheduled: stats.scheduled,
            comments: stats.comments,
            photos: stats.photos,
            primary_photos: stats.primary_photos,
        },
        activity,
    }))
}

impl ActivityType {
    fn parse(kind: &str) -> Result<Self, ApiError> {
        Ok(match kind {
            "recipe_create" => ActivityType::RecipeCreate,
            "comment_create" => ActivityType::CommentCreate,
            "recipe_archived" => ActivityType::RecipeArchived,
            "recipe_scheduled" => ActivityType::RecipeScheduled,
            "photo_created" => ActivityType::PhotoCreated,
            "primary_photo_created" => ActivityType::PrimaryPhotoCreated,
            other => return Err(ApiError::internal(format!("unknown activity {other:?}"))),
        })
    }
}
