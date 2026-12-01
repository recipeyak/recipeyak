//! Port of `recipeyak.api.invite_list_view`.
//!
//! GET /api/v1/invites/

use axum::extract::State;
use chrono::{DateTime, Utc};
use cornucopia::queries::team::user_invites;
use serde::Serialize;
use utoipa::ToSchema;

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;
use crate::urls::avatar_url;

#[derive(Serialize, ToSchema)]
pub struct InviteListItem {
    id: i32,
    created: DateTime<Utc>,
    status: InviteStatus,
    team: InviteTeam,
    creator: InviteCreator,
}

#[derive(Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
enum InviteStatus {
    Accepted,
    Declined,
    Open,
}

#[derive(Serialize, ToSchema)]
struct InviteTeam {
    id: i32,
    name: String,
}

// Like Django's, this is the invited user, not who sent the invite.
#[derive(Serialize, ToSchema)]
struct InviteCreator {
    id: i32,
    email: String,
    avatar_url: String,
}

#[utoipa::path(
    get,
    path = "/api/v1/invites/",
    operation_id = "InviteList",
    responses((status = 200, description = "Successful response.", body = Vec<InviteListItem>)),
)]
pub async fn invites_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
) -> Result<Json<Vec<InviteListItem>>, ApiError> {
    let invites = user_invites()
        .bind(&db, &user.id)
        .all()
        .await?
        .into_iter()
        .map(|row| {
            let status = match row.status.as_str() {
                "accepted" => InviteStatus::Accepted,
                "declined" => InviteStatus::Declined,
                "open" => InviteStatus::Open,
                other => return Err(ApiError::internal(format!("unknown status {other:?}"))),
            };
            Ok(InviteListItem {
                id: row.id,
                created: row.created,
                status,
                team: InviteTeam {
                    id: row.team_id,
                    name: row.team_name,
                },
                creator: InviteCreator {
                    id: row.user_id,
                    avatar_url: avatar_url(
                        &state.config.storage_url,
                        &row.email,
                        row.profile_key.as_deref(),
                    ),
                    email: row.email,
                },
            })
        })
        .collect::<Result<_, ApiError>>()?;
    Ok(Json(invites))
}
