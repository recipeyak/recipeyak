//! Port of `recipeyak.api.member_update_view`.
//!
//! PATCH /api/v1/members/{member_id}/

use axum::extract::State;
use cornucopia::client::Params as _;
use cornucopia::queries::membership::{
    UpdateMembershipLevelParams, membership_with_counts, update_membership_level,
};
use cornucopia::queries::team::team_member;
use serde::Deserialize;
use utoipa::ToSchema;

use super::is_admin;
use super::members::{MemberLevel, MemberListItem};
use crate::AppState;
use crate::db::{Db, from_db};
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct MemberUpdateParams {
    level: MemberLevel,
}

#[utoipa::path(
    patch,
    path = "/api/v1/members/{member_id}/",
    operation_id = "MemberUpdate",
    params(("member_id" = i32, Path)),
    request_body = MemberUpdateParams,
    responses((status = 200, description = "Successful response.", body = MemberListItem)),
)]
pub async fn member_update_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
    Path(member_id): Path<i32>,
    Json(MemberUpdateParams { level }): Json<MemberUpdateParams>,
) -> Result<Json<MemberListItem>, ApiError> {
    let membership = membership_with_counts()
        .bind(&db, &member_id)
        .opt()
        .await?
        .or_not_found()?;
    if !is_admin(&db, membership.team_id, user.id).await? {
        return Err(ApiError::forbidden(
            "insufficient_permissions",
            "must be an admin to edit a membership level",
        ));
    }
    let current: MemberLevel = from_db(&membership.level)?;
    let demoting = current == MemberLevel::Admin && level != MemberLevel::Admin;
    if demoting && membership.team_admins == 1 {
        return Err(ApiError::forbidden(
            "demote_last_admin_error",
            "Can't demote last admin",
        ));
    }
    update_membership_level()
        .params(
            &db,
            &UpdateMembershipLevelParams {
                level: level.as_str(),
                id: member_id,
            },
        )
        .await?;

    let member = team_member().bind(&db, &member_id).one().await?;
    Ok(Json(MemberListItem::from_row(
        &state.config.storage_url,
        member,
    )?))
}
