//! Port of `recipeyak.api.invite_create_view`.
//!
//! POST /api/v1/t/{team_id}/invites/

use cornucopia::client::Params as _;
use cornucopia::queries::invite::{
    InsertInviteParams, InsertInvitedUserParams, insert_invite, insert_invited_user,
};
use cornucopia::queries::team::{ActiveTeamParams, active_team};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::is_admin;
use super::members::MemberLevel;
use crate::db::{Db, Tx};
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::random::{calendar_secret_key, random_string};

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct InviteCreateParams {
    emails: Vec<String>,
    level: MemberLevel,
}

#[derive(Serialize, ToSchema)]
pub struct InviteCreateResponse {
    invite_ids: Vec<i32>,
}

#[utoipa::path(
    post,
    path = "/api/v1/t/{team_id}/invites/",
    operation_id = "InviteCreate",
    params(("team_id" = i32, Path)),
    request_body = InviteCreateParams,
    responses((status = 200, description = "Successful response.", body = InviteCreateResponse)),
)]
pub async fn invite_create_view(
    user: User,
    mut db: Db,
    Path(team_id): Path<i32>,
    Json(params): Json<InviteCreateParams>,
) -> Result<Json<InviteCreateResponse>, ApiError> {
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
    if !is_admin(&db, team_id, user.id).await? {
        return Err(ApiError::forbidden(
            "insufficient_permissions",
            "Must be a team admin to invite members.",
        ));
    }

    let tx = db.transaction().await?;
    let invite_ids = invite(&tx, team_id, user.id, params.level, &params.emails).await?;
    tx.commit().await?;

    Ok(Json(InviteCreateResponse { invite_ids }))
}

/// `Invite.objects.create_invite` for each email, creating users for the ones
/// without an account. Skips blank emails and users who already have a
/// membership or invite.
pub async fn invite(
    tx: &Tx<'_>,
    team_id: i32,
    creator_id: i32,
    level: MemberLevel,
    emails: &[String],
) -> Result<Vec<i32>, ApiError> {
    let mut invite_ids = Vec::new();
    for email in emails {
        let email = normalize_email(email);
        if email.is_empty() {
            continue;
        }
        insert_invited_user()
            .params(
                tx,
                &InsertInvitedUserParams {
                    email: &email,
                    // `set_unusable_password`
                    password: format!("!{}", random_string(40)),
                },
            )
            .await?;
        let invite_id = insert_invite()
            .params(
                tx,
                &InsertInviteParams {
                    team_id,
                    level: level.as_str(),
                    calendar_secret_key: calendar_secret_key(),
                    email: &email,
                    creator_id,
                },
            )
            .opt()
            .await?;
        invite_ids.extend(invite_id);
    }
    Ok(invite_ids)
}

/// `BaseUserManager.normalize_email`, which lowercases only the domain.
fn normalize_email(email: &str) -> String {
    let email = email.trim();
    match email.rsplit_once('@') {
        Some((name, domain)) => format!("{name}@{}", domain.to_lowercase()),
        None => email.to_owned(),
    }
}
