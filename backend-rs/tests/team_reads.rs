//! GET /api/v1/t/, /api/v1/t/{team_id}/, /api/v1/t/{team_id}/members/ and
//! /api/v1/invites/

mod common;

use axum::http::StatusCode;
use common::{Setup, TestDb, create_account, execute, insert, setup};
use serde_json::json;

/// An invite from `team_id` to `user_id`, which is an inactive membership.
async fn invite(db: &TestDb, team_id: i32, user_id: i32, creator_id: i32) -> i32 {
    let membership_id = insert(
        db,
        "INSERT INTO core_membership (team_id, user_id, level, is_active, calendar_sync_enabled, calendar_secret_key, created, modified)
         VALUES ($1, $2, 'contributor', false, false, 'secret', now(), now()) RETURNING id",
        &[&team_id, &user_id],
    )
    .await;
    insert(
        db,
        "INSERT INTO core_invite (membership_id, creator_id, status, created, modified)
         VALUES ($1, $2, 'open', now(), now()) RETURNING id",
        &[&membership_id, &creator_id],
    )
    .await
}

#[tokio::test]
async fn lists_teams_including_invites() {
    let Setup { db, account, app } = setup().await;
    let bob = create_account(&db, "bob@example.com").await;
    invite(&db, bob.team_id, account.user_id, bob.user_id).await;

    let body = app.get("/api/v1/t/").await.json();

    let teams: Vec<_> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|t| (t["id"].clone(), t["members"].clone()))
        .collect();
    assert_eq!(
        teams,
        [
            (json!(account.team_id), json!(1)),
            (json!(bob.team_id), json!(2)),
        ]
    );
}

#[tokio::test]
async fn retrieves_and_lists_members_of_active_teams_only() {
    let Setup { db, account, app } = setup().await;
    let bob = create_account(&db, "bob@example.com").await;
    invite(&db, bob.team_id, account.user_id, bob.user_id).await;
    execute(
        &db,
        "UPDATE core_myuser SET name = 'Alice' WHERE id = $1",
        &[&account.user_id],
    )
    .await;

    let team = app.get(&format!("/api/v1/t/{}/", account.team_id)).await;
    assert_eq!(
        team.json(),
        json!({"id": account.team_id, "name": "Household"})
    );
    let members = app
        .get(&format!("/api/v1/t/{}/members/", account.team_id))
        .await
        .json();
    assert_eq!(members[0]["level"], "admin");
    assert_eq!(
        members[0]["user"],
        json!({
            "id": account.user_id,
            "name": "Alice",
            "avatar_url": "/avatar/c160f8cc69a4f0bf2b0362752353d060?d=identicon&r=g",
            "email": "alice@example.com",
        })
    );

    // only invited to bob's team
    for uri in [
        format!("/api/v1/t/{}/", bob.team_id),
        format!("/api/v1/t/{}/members/", bob.team_id),
    ] {
        assert_eq!(app.get(&uri).await.status, StatusCode::NOT_FOUND, "{uri}");
    }
}

#[tokio::test]
async fn lists_the_users_invites() {
    let Setup { db, account, app } = setup().await;
    let bob = create_account(&db, "bob@example.com").await;
    let invite_id = invite(&db, bob.team_id, account.user_id, bob.user_id).await;

    let body = app.get("/api/v1/invites/").await.json();

    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["id"], invite_id);
    assert_eq!(body[0]["status"], "open");
    assert_eq!(
        body[0]["team"],
        json!({"id": bob.team_id, "name": "Household"})
    );
    // Django's quirk: the invited user, not bob
    assert_eq!(body[0]["creator"]["id"], account.user_id);
}
