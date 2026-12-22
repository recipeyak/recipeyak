//! Ports of `recipeyak.api.invite_accept_view` and `invite_decline_view`.
//!
//! POST /api/v1/invites/{invite_id}/accept/
//! POST /api/v1/invites/{invite_id}/decline/

use cornucopia::client::Params as _;
use cornucopia::queries::invite::{
    AcceptInviteParams, DeclineInviteParams, accept_invite, decline_invite,
};
use serde::Serialize;
use utoipa::ToSchema;

use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};

#[derive(Serialize, ToSchema)]
pub struct InviteRespondResponse {
    detail: &'static str,
}

#[utoipa::path(
    post,
    path = "/api/v1/invites/{invite_id}/accept/",
    operation_id = "InviteAccept",
    params(("invite_id" = i32, Path)),
    responses((status = 200, description = "Successful response.", body = InviteRespondResponse)),
)]
pub async fn accept_view(
    user: User,
    db: Db,
    Path(invite_id): Path<i32>,
) -> Result<Json<InviteRespondResponse>, ApiError> {
    accept_invite()
        .params(
            &db,
            &AcceptInviteParams {
                id: invite_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    Ok(Json(InviteRespondResponse {
        detail: "accepted invite",
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/invites/{invite_id}/decline/",
    operation_id = "InviteDecline",
    params(("invite_id" = i32, Path)),
    responses((status = 200, description = "Successful response.", body = InviteRespondResponse)),
)]
pub async fn decline_view(
    user: User,
    db: Db,
    Path(invite_id): Path<i32>,
) -> Result<Json<InviteRespondResponse>, ApiError> {
    decline_invite()
        .params(
            &db,
            &DeclineInviteParams {
                id: invite_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    Ok(Json(InviteRespondResponse {
        detail: "declined invite",
    }))
}
