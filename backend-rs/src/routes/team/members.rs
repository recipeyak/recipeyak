//! Port of `recipeyak.api.member_list_view`.
//!
//! GET /api/v1/t/{team_id}/members/

use axum::extract::State;
use chrono::{DateTime, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::team::{ActiveTeamParams, active_team, team_members};
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::urls::avatar_url;

#[derive(Serialize, ToSchema)]
pub struct MemberListItem {
    id: i32,
    created: DateTime<Utc>,
    level: MemberLevel,
    user: Member,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum MemberLevel {
    Admin,
    Contributor,
}

#[derive(Serialize, ToSchema)]
struct Member {
    id: i32,
    #[schema(required)]
    name: Option<String>,
    avatar_url: String,
    email: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/t/{team_id}/members/",
    operation_id = "MemberList",
    params(("team_id" = i32, Path)),
    responses((status = 200, description = "Successful response.", body = Vec<MemberListItem>)),
)]
pub async fn members_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
    Path(team_id): Path<i32>,
) -> Result<Json<Vec<MemberListItem>>, ApiError> {
    // get_team_by_id
    active_team()
        .params(
            &db,
            &ActiveTeamParams {
                team_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    let members = team_members()
        .bind(&db, &team_id)
        .all()
        .await?
        .into_iter()
        .map(|row| {
            let level = match row.level.as_str() {
                "admin" => MemberLevel::Admin,
                "contributor" => MemberLevel::Contributor,
                other => return Err(ApiError::internal(format!("unknown level {other:?}"))),
            };
            Ok(MemberListItem {
                id: row.id,
                created: row.created,
                level,
                user: Member {
                    id: row.user_id,
                    avatar_url: avatar_url(
                        &state.config.storage_url,
                        &row.email,
                        row.profile_key.as_deref(),
                    ),
                    name: row.name,
                    email: row.email,
                },
            })
        })
        .collect::<Result<_, ApiError>>()?;
    Ok(Json(members))
}
