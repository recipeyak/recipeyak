//! Port of `recipeyak.api.ical_retrieve_view`: a team's schedule for
//! calendar apps, behind the membership's secret key. Calendar sync has to
//! be on, and it covers the last 2 years.
//!
//! GET /t/{team_id}/ical/{ical_id}/schedule.ics
//! GET /t/{team_id}/ical/{ical_id}/calendar/{calendar_id}/schedule.ics

use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::Days;
use cornucopia::client::Params as _;
use cornucopia::queries::calendar::{CalendarExistsParams, calendar_exists};
use cornucopia::queries::ical::{
    IcalEventsParams, IcalTeamNameParams, IcalUserCalendarParams, ical_events, ical_team_name,
    ical_user_calendar,
};

use crate::AppState;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Path;
use crate::ical::{Calendar, Event};
use crate::slug::slugify;

pub const TEAM_PATH: &str = "/t/{team_id}/ical/{ical_id}/schedule.ics";
pub const CALENDAR_PATH: &str = "/t/{team_id}/ical/{ical_id}/calendar/{calendar_id}/schedule.ics";

pub async fn team_view(
    State(state): State<AppState>,
    Path((team_id, ical_id)): Path<(i32, String)>,
) -> Result<Response, ApiError> {
    ical(state, team_id, ical_id, None).await
}

pub async fn calendar_view(
    State(state): State<AppState>,
    Path((team_id, ical_id, calendar_id)): Path<(i32, String, i32)>,
) -> Result<Response, ApiError> {
    ical(state, team_id, ical_id, Some(calendar_id)).await
}

async fn ical(
    state: AppState,
    team_id: i32,
    secret_key: String,
    calendar_id: Option<i32>,
) -> Result<Response, ApiError> {
    let db: Db = state.pool.get().await?;
    let (pinned_calendar_id, team_name) = tokio::try_join!(
        async {
            ical_user_calendar()
                .params(
                    &db,
                    &IcalUserCalendarParams {
                        team_id,
                        secret_key: &secret_key,
                    },
                )
                .opt()
                .await
        },
        async {
            ical_team_name()
                .params(
                    &db,
                    &IcalTeamNameParams {
                        team_id,
                        secret_key: &secret_key,
                    },
                )
                .opt()
                .await
        },
    )?;
    let Some(pinned_calendar_id) = pinned_calendar_id else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    if let Some(id) = calendar_id {
        let exists = calendar_exists()
            .params(&db, &CalendarExistsParams { id, team_id })
            .one()
            .await?;
        if !exists {
            return Ok((
                StatusCode::FORBIDDEN,
                [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
                "You don't have permission to view this calendar",
            )
                .into_response());
        }
    }
    let Some(team_name) = team_name else {
        return Ok(StatusCode::NOT_FOUND.into_response());
    };
    let events = ical_events()
        .params(
            &db,
            &IcalEventsParams {
                team_id,
                calendar_id: calendar_id.or(pinned_calendar_id),
            },
        )
        .all()
        .await?;
    let mut calendar = Calendar::new(
        "-//Recipe Yak//Schedule//EN",
        "Scheduled Recipes",
        format_args!("Recipe Yak Schedule for Team {team_name}"),
        events.len(),
    );
    for event in &events {
        let time = event.recipe_time.as_deref().unwrap_or_default();
        let prefix = if time.is_empty() { "" } else { "Takes about " };
        calendar.push(&Event {
            id: format_args!("core_scheduledrecipe:{}", event.id),
            description: format_args!("{prefix}{time}"),
            url: format_args!(
                "https://recipeyak.com/recipes/{}-{}",
                event.recipe_id,
                slugify(&event.recipe_name)
            ),
            start: event.on,
            end: event.on + Days::new(1),
            summary: &event.recipe_name,
            created: event.created,
            modified: event.created,
        });
    }
    Ok(([(header::CONTENT_TYPE, "text/calendar")], calendar.finish()).into_response())
}
