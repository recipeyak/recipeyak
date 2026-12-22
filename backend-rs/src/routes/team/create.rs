//! Port of `recipeyak.api.team_create_view`.
//!
//! POST /api/v1/t/

use cornucopia::client::Params as _;
use cornucopia::queries::membership::{InsertAdminParams, insert_admin};
use cornucopia::queries::team::insert_team;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::invite_create::invite;
use super::members::MemberLevel;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::extract::user::User;
use crate::random::calendar_secret_key;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct TeamCreateParams {
    name: String,
    emails: Vec<String>,
    level: MemberLevel,
}

#[derive(Serialize, ToSchema)]
pub struct TeamCreateResponse {
    id: i32,
    name: String,
}

#[utoipa::path(
    post,
    path = "/api/v1/t/",
    operation_id = "TeamCreate",
    request_body = TeamCreateParams,
    responses((status = 200, description = "Successful response.", body = TeamCreateResponse)),
)]
pub async fn create_view(
    user: User,
    mut db: Db,
    Json(params): Json<TeamCreateParams>,
) -> Result<Json<TeamCreateResponse>, ApiError> {
    let tx = db.transaction().await?;
    let id = insert_team().bind(&tx, &params.name).one().await?;
    insert_admin()
        .params(
            &tx,
            &InsertAdminParams {
                team_id: id,
                user_id: user.id,
                calendar_secret_key: calendar_secret_key(),
            },
        )
        .await?;
    // Django 500s for repeated emails or the user's own; this skips them, as
    // both do when inviting to an existing team.
    invite(&tx, id, user.id, params.level, &params.emails).await?;
    tx.commit().await?;

    Ok(Json(TeamCreateResponse {
        id,
        name: params.name,
    }))
}
