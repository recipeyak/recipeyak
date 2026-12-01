//! Port of `recipeyak.api.team_list_view`.
//!
//! GET /api/v1/t/

use chrono::{DateTime, Utc};
use cornucopia::queries::team::user_teams;
use serde::Serialize;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;

#[derive(Serialize, ToSchema)]
pub struct TeamListItem {
    id: i32,
    name: String,
    created: DateTime<Utc>,
    members: i64,
}

#[utoipa::path(
    get,
    path = "/api/v1/t/",
    operation_id = "TeamList",
    responses((status = 200, description = "Successful response.", body = Vec<TeamListItem>)),
)]
pub async fn list_view(user: User, db: Db) -> Result<Json<Vec<TeamListItem>>, ApiError> {
    let teams = user_teams()
        .bind(&db, &user.id)
        .map(|row| TeamListItem {
            id: row.id,
            name: row.name.into(),
            created: row.created,
            members: row.members,
        })
        .all()
        .await?;
    Ok(Json(teams))
}
