//! POST /api/v1/t/{team_id}/invites/, /api/v1/invites/{invite_id}/accept/
//! and /api/v1/invites/{invite_id}/decline/

use crate::common::{
    Setup, TestApp, count, create_account, login, membership_id, query_one, setup,
};
use axum::http::StatusCode;
use serde_json::{Value, json};

/// Invite the emails to the team as admins, returning the invites' ids.
async fn invite(app: &TestApp, team_id: i32, emails: &[&str]) -> Vec<Value> {
    let response = app
        .post(
            &format!("/api/v1/t/{team_id}/invites/"),
            json!({"emails": emails, "level": "admin"}),
        )
        .await;
    assert_eq!(response.status, StatusCode::OK);
    response.json()["invite_ids"].as_array().unwrap().clone()
}

#[tokio::test]
async fn accepting_invite_makes_user_a_member() {
    let Setup { db, account, app } = setup().await;
    let bob = create_account(&db, "bob@example.com").await;
    let bob_app = app.with_session(&login(&db, bob.user_id).await);
    let team_url = format!("/api/v1/t/{}/", account.team_id);

    let ids = invite(&app, account.team_id, &["bob@example.com"]).await;

    let [id] = &ids[..] else { panic!("{ids:?}") };
    assert_eq!(bob_app.get(&team_url).await.status, StatusCode::NOT_FOUND);
    let accept_url = format!("/api/v1/invites/{id}/accept/");
    // Only the invited user can accept.
    assert_eq!(
        app.post(&accept_url, json!({})).await.status,
        StatusCode::NOT_FOUND
    );
    let response = bob_app.post(&accept_url, json!({})).await;
    assert_eq!(response.json(), json!({"detail": "accepted invite"}));
    assert_eq!(bob_app.get(&team_url).await.status, StatusCode::OK);
    assert_eq!(
        bob_app.get("/api/v1/invites/").await.json()[0]["status"],
        "accepted"
    );

    // Removing the member removes the invite too.
    let member_id = membership_id(&db, account.team_id, bob.user_id).await;
    let response = app.delete(&format!("/api/v1/members/{member_id}/")).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(count(&db, "SELECT count(*) FROM core_invite", &[]).await, 0);
}

#[tokio::test]
async fn declining_invite_leaves_user_out() {
    let Setup { db, account, app } = setup().await;
    let bob = create_account(&db, "bob@example.com").await;
    let bob_app = app.with_session(&login(&db, bob.user_id).await);
    let ids = invite(&app, account.team_id, &["bob@example.com"]).await;
    let url = format!("/api/v1/invites/{}/decline/", ids[0]);

    assert_eq!(
        app.post(&url, json!({})).await.status,
        StatusCode::NOT_FOUND
    );
    let response = bob_app.post(&url, json!({})).await;

    assert_eq!(response.json(), json!({"detail": "declined invite"}));
    let row = query_one(
        &db,
        "SELECT i.status, m.is_active FROM core_invite i JOIN core_membership m ON m.id = i.membership_id",
        &[],
    )
    .await;
    assert_eq!(
        (row.get::<_, String>(0), row.get::<_, bool>(1)),
        ("declined".into(), false)
    );
}

#[tokio::test]
async fn skips_members_and_existing_invites() {
    let Setup { account, app, .. } = setup().await;
    assert_eq!(
        invite(&app, account.team_id, &["bob@example.com"])
            .await
            .len(),
        1
    );

    let ids = invite(
        &app,
        account.team_id,
        &["alice@example.com", "Bob@example.com", ""],
    )
    .await;

    assert!(ids.is_empty(), "{ids:?}");
}

#[tokio::test]
async fn only_active_admins_can_invite() {
    let Setup { db, account, app } = setup().await;
    let bob = create_account(&db, "bob@example.com").await;
    let bob_app = app.with_session(&login(&db, bob.user_id).await);
    let url = format!("/api/v1/t/{}/invites/", account.team_id);
    let body = json!({"emails": ["new@example.com"], "level": "admin"});

    assert_eq!(
        bob_app.post(&url, body.clone()).await.status,
        StatusCode::NOT_FOUND
    );
    // A pending admin invite isn't enough.
    invite(&app, account.team_id, &["bob@example.com"]).await;
    assert_eq!(
        bob_app.post(&url, body.clone()).await.status,
        StatusCode::NOT_FOUND
    );
    crate::common::execute(
        &db,
        "UPDATE core_membership SET is_active = true, level = 'contributor' WHERE team_id = $1 AND user_id = $2",
        &[&account.team_id, &bob.user_id],
    )
    .await;
    let response = bob_app.post(&url, body).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "insufficient_permissions");
    assert_eq!(count(&db, "SELECT count(*) FROM core_myuser", &[]).await, 2);
}

#[tokio::test]
async fn rejects_unknown_level() {
    let Setup { account, app, .. } = setup().await;

    let response = app
        .post(
            &format!("/api/v1/t/{}/invites/", account.team_id),
            json!({"emails": [], "level": "owner"}),
        )
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "validation_error");
}
