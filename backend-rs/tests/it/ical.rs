//! GET /t/{team_id}/ical/{ical_id}/schedule.ics and
//! /t/{team_id}/ical/{ical_id}/calendar/{calendar_id}/schedule.ics

use crate::common::{
    Account, Setup, TestApp, create_account, create_calendar, create_recipe, date, execute,
    schedule_recipe, setup,
};
use axum::http::{StatusCode, header};

async fn enable_sync(db: &crate::common::TestDb, account: &Account) {
    execute(
        db,
        "UPDATE core_membership SET calendar_sync_enabled = true, calendar_secret_key = 'key123' WHERE user_id = $1",
        &[&account.user_id],
    )
    .await;
}

#[tokio::test]
async fn returns_the_pinned_calendar_without_a_session() {
    let Setup { db, account, .. } = setup().await;
    enable_sync(&db, &account).await;
    let recipe = create_recipe(&db, account.team_id, "Crème Brûlée, Classic").await;
    execute(
        &db,
        "UPDATE core_recipe SET \"time\" = '1 hour' WHERE id = $1",
        &[&recipe],
    )
    .await;
    let scheduled = schedule_recipe(&db, &account, recipe, date("2030-07-06")).await;
    execute(
        &db,
        "UPDATE core_scheduledrecipe SET created = '2026-01-02T03:04:05Z' WHERE id = $1",
        &[&scheduled],
    )
    .await;
    let app = TestApp::new(&db);

    let response = app
        .get(&format!("/t/{}/ical/key123/schedule.ics", account.team_id))
        .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.headers[header::CONTENT_TYPE], "text/calendar");
    assert_eq!(
        String::from_utf8(response.body).unwrap(),
        format!(
            "BEGIN:VCALENDAR\r\nPRODID:-//Recipe Yak//Schedule//EN\r\nCALSCALE:GREGORIAN\r\nVERSION:2.0\r\n\
             X-WR-CALNAME:Scheduled Recipes\r\nX-WR-CALDESC:Recipe Yak Schedule for Team Household\r\n\
             BEGIN:VEVENT\r\nCREATED:20260102T030405Z\r\nDESCRIPTION:Takes about 1 hour\r\n\
             DTEND;VALUE=DATE:20300707\r\nDTSTAMP:20260102T030405Z\r\nDTSTART;VALUE=DATE:20300706\r\n\
             LAST-MODIFIED:20260102T030405Z\r\nSUMMARY:Crème Brûlée\\, Classic\r\nTRANSP:TRANSPARENT\r\n\
             UID:core_scheduledrecipe:{scheduled}\r\n\
             URL:https://recipeyak.com/recipes/{recipe}-creme-brulee-classic\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n"
        )
    );

    let head = app
        .head(&format!("/t/{}/ical/key123/schedule.ics", account.team_id))
        .await;
    assert_eq!(head.status, StatusCode::OK);
    assert!(head.body.is_empty());
}

#[tokio::test]
async fn includes_old_scheduled_recipes() {
    let Setup { db, account, .. } = setup().await;
    enable_sync(&db, &account).await;
    let recipe = create_recipe(&db, account.team_id, "Soup").await;
    let scheduled = schedule_recipe(&db, &account, recipe, date("2015-07-06")).await;
    execute(
        &db,
        "UPDATE core_scheduledrecipe SET created = '2015-07-01T00:00:00Z' WHERE id = $1",
        &[&scheduled],
    )
    .await;
    let app = TestApp::new(&db);

    let response = app
        .get(&format!("/t/{}/ical/key123/schedule.ics", account.team_id))
        .await;

    let body = String::from_utf8(response.body).unwrap();
    assert!(body.contains("DTSTART;VALUE=DATE:20150706"), "{body}");
}

#[tokio::test]
async fn picks_a_calendar_in_the_team() {
    let Setup { db, account, .. } = setup().await;
    enable_sync(&db, &account).await;
    let lunches = Account {
        calendar_id: create_calendar(&db, account.team_id, "Lunches").await,
        ..account
    };
    let recipe = create_recipe(&db, account.team_id, "Soup").await;
    schedule_recipe(&db, &lunches, recipe, date("2030-07-06")).await;
    let other = create_account(&db, "bob@example.com").await;
    let app = TestApp::new(&db);
    let uri = |calendar_id: i32| {
        format!(
            "/t/{}/ical/key123/calendar/{calendar_id}/schedule.ics",
            account.team_id
        )
    };

    let body = String::from_utf8(app.get(&uri(lunches.calendar_id)).await.body).unwrap();
    assert!(body.contains("SUMMARY:Soup"), "{body}");
    let pinned = app
        .get(&format!("/t/{}/ical/key123/schedule.ics", account.team_id))
        .await;
    assert!(
        !String::from_utf8(pinned.body)
            .unwrap()
            .contains("SUMMARY:Soup")
    );

    let forbidden = app.get(&uri(other.calendar_id)).await;
    assert_eq!(forbidden.status, StatusCode::FORBIDDEN);
    assert_eq!(
        forbidden.body,
        b"You don't have permission to view this calendar"
    );
}

#[tokio::test]
async fn needs_the_key_and_sync_enabled() {
    let Setup { db, account, .. } = setup().await;
    let app = TestApp::new(&db);
    // sync is off, with the default key
    let off = app
        .get(&format!("/t/{}/ical/secret/schedule.ics", account.team_id))
        .await;
    assert_eq!(off.status, StatusCode::NOT_FOUND);

    enable_sync(&db, &account).await;
    for uri in [
        format!("/t/{}/ical/wrong/schedule.ics", account.team_id),
        "/t/999/ical/key123/schedule.ics".to_owned(),
        "/t/abc/ical/key123/schedule.ics".to_owned(),
    ] {
        assert_eq!(app.get(&uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}
