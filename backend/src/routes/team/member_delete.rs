//! Port of `recipeyak.api.member_delete_view`.
//!
//! DELETE /api/v1/members/{member_id}/

use axum::http::StatusCode;
use cornucopia::client::Params as _;
use cornucopia::queries::membership::{delete_membership, membership_with_counts};
use cornucopia::queries::team::{IsActiveMemberParams, is_active_member};

use super::is_admin;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Path;
use crate::extract::user::User;

/// Admins can remove any member of the team, and members can remove themselves.
#[utoipa::path(
    delete,
    path = "/api/v1/members/{member_id}/",
    operation_id = "MemberDelete",
    params(("member_id" = i32, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn member_delete_view(
    user: User,
    db: Db,
    Path(member_id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    let membership = membership_with_counts()
        .bind(&db, &member_id)
        .opt()
        .await?
        .or_not_found()?;
    let is_member = is_active_member()
        .params(
            &db,
            &IsActiveMemberParams {
                team_id: membership.team_id,
                user_id: user.id,
            },
        )
        .one()
        .await?;
    if !is_member {
        return Err(ApiError::forbidden(
            "not_a_team_member",
            "Not a member of the team",
        ));
    }
    if membership.user_id != user.id && !is_admin(&db, membership.team_id, user.id).await? {
        return Err(ApiError::forbidden(
            "admin_required",
            "Must be an admin to edit another member",
        ));
    }
    if membership.team_memberships == 1 {
        return Err(ApiError::bad_request(
            "demote_last_admin",
            "cannot delete last member of team",
        ));
    }
    delete_membership().bind(&db, &member_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
