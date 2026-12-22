//! `Team`, the user's selected team, mirroring `get_team`, and `TeamAdmin`, for
//! the team in the path.

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use cornucopia::client::Params as _;
use cornucopia::queries::membership::{IsTeamAdminParams, is_team_admin};
use cornucopia::queries::team::{
    ActiveTeamParams, IsActiveMemberParams, active_team, is_active_member,
};

use crate::AppState;
use crate::error::{ApiError, OrNotFound};
use crate::extract::Path;
use crate::extract::user::User;

#[derive(Clone)]
pub struct Team {
    pub id: i32,
}

/// Cached on the request like `User`, so `Calendar` can reuse it.
impl FromRequestParts<AppState> for Team {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        if let Some(team) = parts.extensions.get::<Team>() {
            return Ok(team.clone());
        }
        let team = selected_team(parts, state).await?;
        parts.extensions.insert(team.clone());
        Ok(team)
    }
}

/// Instrumented here rather than on the extractor so cache hits don't add spans.
#[tracing::instrument(name = "Team", skip_all, fields(sentry.op = "extract"))]
async fn selected_team(parts: &mut Parts, state: &AppState) -> Result<Team, ApiError> {
    let user = User::from_request_parts(parts, state).await?;

    let id = user
        .schedule_team_id
        .ok_or_else(|| ApiError::internal("should always have a team selected"))?;
    let client = state.pool.get().await?;
    let is_member = is_active_member()
        .params(
            &client,
            &IsActiveMemberParams {
                team_id: id,
                user_id: user.id,
            },
        )
        .one()
        .await?;
    if !is_member {
        return Err(ApiError::NotFound);
    }

    Ok(Team { id })
}

/// Requires the user to be an admin of the team in the path's `team_id`, which
/// has to be its only param. Rejects with a 404 when they aren't an active
/// member and `insufficient_permissions` when they aren't an admin.
///
/// Put it before `Db`, like `User`.
pub struct TeamAdmin {
    pub team_id: i32,
}

impl FromRequestParts<AppState> for TeamAdmin {
    type Rejection = ApiError;

    #[tracing::instrument(name = "TeamAdmin", skip_all, fields(sentry.op = "extract"))]
    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = User::from_request_parts(parts, state).await?;
        let Path(team_id) = Path::<i32>::from_request_parts(parts, state).await?;

        let client = state.pool.get().await?;
        active_team()
            .params(
                &client,
                &ActiveTeamParams {
                    team_id,
                    user_id: user.id,
                },
            )
            .opt()
            .await?
            .or_not_found()?;
        let is_admin = is_team_admin()
            .params(
                &client,
                &IsTeamAdminParams {
                    team_id,
                    user_id: user.id,
                },
            )
            .one()
            .await?;
        if !is_admin {
            return Err(ApiError::forbidden(
                "insufficient_permissions",
                "Must be a team admin.",
            ));
        }

        Ok(TeamAdmin { team_id })
    }
}
