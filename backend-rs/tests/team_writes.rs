//! POST /api/v1/t/, PATCH and DELETE /api/v1/t/{team_id}/, and
//! PATCH and DELETE /api/v1/members/{member_id}/

mod common;

use axum::http::StatusCode;
use common::{
    Setup, TestDb, add_member, count, create_account, create_recipe, create_team, create_user,
    execute, fill_recipe, login, membership_id, query_one, setup,
};
use serde_json::json;

async fn add_contributor(db: &TestDb, team_id: i32, email: &str) -> i32 {
    let user_id = create_user(db, email).await;
    add_member(db, team_id, user_id).await;
    execute(
        db,
        "UPDATE core_membership SET level = 'contributor' WHERE user_id = $1",
        &[&user_id],
    )
    .await;
    user_id
}

/// Make every membership of the user an invite they haven't accepted.
async fn deactivate(db: &TestDb, user_id: i32) {
    execute(
        db,
        "UPDATE core_membership SET is_active = false WHERE user_id = $1",
        &[&user_id],
    )
    .await;
}

#[tokio::test]
async fn creates_team_with_admin_and_invites() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;

    let response = app
        .post(
            "/api/v1/t/",
            json!({
                "name": "Cooks",
                // The user's own email, a blank, and a repeat are skipped.
                "emails": ["alice@example.com", "", "BOB@example.com", "bob@example.com", "New@Example.COM"],
                "level": "contributor",
            }),
        )
        .await;

    assert_eq!(response.status, StatusCode::OK);
    let team_id = i32::try_from(response.json()["id"].as_i64().unwrap()).unwrap();
    assert_eq!(response.json(), json!({"id": team_id, "name": "Cooks"}));
    let client = db.get().await.unwrap();
    let members: Vec<(String, String, bool, Option<String>)> = client
        .query(
            "SELECT u.email::text, m.level, m.is_active, i.status
             FROM core_membership m
             JOIN core_myuser u ON u.id = m.user_id
             LEFT JOIN core_invite i ON i.membership_id = m.id AND i.creator_id = $2
             WHERE m.team_id = $1
             ORDER BY m.id",
            &[&team_id, &account.user_id],
        )
        .await
        .unwrap()
        .into_iter()
        .map(|row| (row.get(0), row.get(1), row.get(2), row.get(3)))
        .collect();
    let invited = |email: &str| {
        (
            email.to_string(),
            "contributor".to_string(),
            false,
            Some("open".to_string()),
        )
    };
    assert_eq!(
        members,
        [
            ("alice@example.com".into(), "admin".into(), true, None),
            invited("bob@example.com"),
            invited("New@example.com"),
        ]
    );
    membership_id(&db, team_id, bob).await;
    // Invited users can't log in with a password.
    let row = query_one(
        &db,
        "SELECT password FROM core_myuser WHERE email = 'new@example.com'",
        &[],
    )
    .await;
    assert!(row.get::<_, String>(0).starts_with('!'));
}

#[tokio::test]
async fn only_active_admins_can_rename_team() {
    let Setup { db, account, app } = setup().await;
    let url = format!("/api/v1/t/{}/", account.team_id);
    let contributor = add_contributor(&db, account.team_id, "bob@example.com").await;
    let contributor = app.with_session(&login(&db, contributor).await);
    let invited = create_user(&db, "carol@example.com").await;
    add_member(&db, account.team_id, invited).await;
    deactivate(&db, invited).await;
    let invited = app.with_session(&login(&db, invited).await);
    let body = json!({"name": "Renamed"});

    assert_eq!(
        invited.patch(&url, body.clone()).await.status,
        StatusCode::NOT_FOUND
    );
    let response = contributor.patch(&url, body.clone()).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "insufficient_permissions");

    let response = app.patch(&url, body).await;
    assert_eq!(
        response.json(),
        json!({"id": account.team_id, "name": "Renamed"})
    );
    assert_eq!(app.get(&url).await.json()["name"], "Renamed");
}

#[tokio::test]
async fn deletes_team_and_what_cascades_from_it() {
    let Setup { db, account, app } = setup().await;
    let other_team_id = create_team(&db, "Other").await;
    add_member(&db, other_team_id, account.user_id).await;
    let other_recipe_id = create_recipe(&db, other_team_id, "Waffles").await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    fill_recipe(&db, &account, recipe_id).await;
    // A version from when the other team's recipe was on this team.
    execute(
        &db,
        "INSERT INTO recipe_historical (recipe_id, team_id, name, created, modified)
         VALUES ($1, $2, 'Waffles', now(), now())",
        &[&other_recipe_id, &account.team_id],
    )
    .await;
    app.post(
        &format!("/api/v1/t/{}/invites/", account.team_id),
        json!({"emails": ["bob@example.com"], "level": "admin"}),
    )
    .await;
    assert_eq!(count(&db, "SELECT count(*) FROM core_invite", &[]).await, 1);

    let response = app.delete(&format!("/api/v1/t/{}/", account.team_id)).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    for (table, expected) in [
        ("core_team", 1),
        ("core_membership", 1),
        ("core_recipe", 1),
        ("core_invite", 0),
        ("core_calendar", 0),
        ("core_scheduledrecipe", 0),
        ("schedule_event", 0),
        ("recipe_historical", 0),
        ("ingredient_historical", 0),
        ("section_historical", 0),
        ("step_historical", 0),
        ("core_note", 0),
        ("core_myuser", 2),
    ] {
        let remaining = count(&db, &format!("SELECT count(*) FROM {table}"), &[]).await;
        assert_eq!(remaining, expected, "{table}");
    }
    let row = query_one(
        &db,
        "SELECT schedule_team_id, pinned_calendar_id FROM core_myuser WHERE id = $1",
        &[&account.user_id],
    )
    .await;
    assert_eq!(
        (row.get::<_, Option<i32>>(0), row.get::<_, Option<i32>>(1)),
        (None, None)
    );
}

#[tokio::test]
async fn cannot_delete_last_team_or_without_being_admin() {
    let Setup { db, account, app } = setup().await;
    let url = format!("/api/v1/t/{}/", account.team_id);
    // Bob has another team, so being a contributor is what stops him.
    let bob = create_account(&db, "bob@example.com").await;
    add_member(&db, account.team_id, bob.user_id).await;
    execute(
        &db,
        "UPDATE core_membership SET level = 'contributor' WHERE team_id = $1 AND user_id = $2",
        &[&account.team_id, &bob.user_id],
    )
    .await;
    let bob_app = app.with_session(&login(&db, bob.user_id).await);

    for (app, code) in [(&app, "forbidden"), (&bob_app, "insufficient_permissions")] {
        let response = app.delete(&url).await;
        assert_eq!(response.status, StatusCode::FORBIDDEN);
        assert_eq!(response.json()["error"]["code"], code);
    }
    let other = app.delete(&format!("/api/v1/t/{}/", bob.team_id)).await;
    assert_eq!(other.status, StatusCode::NOT_FOUND);
    assert_eq!(count(&db, "SELECT count(*) FROM core_team", &[]).await, 2);
}

#[tokio::test]
async fn admin_updates_member_level() {
    let Setup { db, account, app } = setup().await;
    let bob = add_contributor(&db, account.team_id, "bob@example.com").await;
    let member_id = membership_id(&db, account.team_id, bob).await;
    let url = format!("/api/v1/members/{member_id}/");

    let mut body = app.patch(&url, json!({"level": "admin"})).await.json();

    assert!(body["created"].take().is_string());
    let avatar_url = body["user"]["avatar_url"].take();
    assert!(avatar_url.as_str().unwrap().starts_with("/avatar/"));
    assert_eq!(
        body,
        json!({
            "id": member_id,
            "created": null,
            "level": "admin",
            "user": {"id": bob, "name": null, "avatar_url": null, "email": "bob@example.com"},
        })
    );
    // With another admin, Alice can step down, and then can't undo it.
    let alice = membership_id(&db, account.team_id, account.user_id).await;
    let url = format!("/api/v1/members/{alice}/");
    let response = app.patch(&url, json!({"level": "contributor"})).await;
    assert_eq!(response.json()["level"], "contributor");
    let response = app.patch(&url, json!({"level": "admin"})).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "insufficient_permissions");
}

#[tokio::test]
async fn cannot_demote_last_admin_or_remove_last_member() {
    let Setup { db, account, app } = setup().await;
    let member_id = membership_id(&db, account.team_id, account.user_id).await;
    let url = format!("/api/v1/members/{member_id}/");

    let demoted = app.patch(&url, json!({"level": "contributor"})).await;
    assert_eq!(demoted.status, StatusCode::FORBIDDEN);
    assert_eq!(demoted.json()["error"]["code"], "demote_last_admin_error");

    let removed = app.delete(&url).await;
    assert_eq!(removed.status, StatusCode::BAD_REQUEST);
    assert_eq!(removed.json()["error"]["code"], "demote_last_admin");
}

#[tokio::test]
async fn members_remove_themselves_and_admins_remove_anyone() {
    let Setup { db, account, app } = setup().await;
    let bob = add_contributor(&db, account.team_id, "bob@example.com").await;
    let carol = add_contributor(&db, account.team_id, "carol@example.com").await;
    let outsider = create_account(&db, "dave@example.com").await;
    let bob_app = app.with_session(&login(&db, bob).await);
    let outsider_app = app.with_session(&login(&db, outsider.user_id).await);
    let bob_url = format!(
        "/api/v1/members/{}/",
        membership_id(&db, account.team_id, bob).await
    );
    let carol_url = format!(
        "/api/v1/members/{}/",
        membership_id(&db, account.team_id, carol).await
    );

    let response = outsider_app.delete(&carol_url).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "not_a_team_member");
    let response = bob_app.delete(&carol_url).await;
    assert_eq!(response.status, StatusCode::FORBIDDEN);
    assert_eq!(response.json()["error"]["code"], "admin_required");

    assert_eq!(
        bob_app.delete(&bob_url).await.status,
        StatusCode::NO_CONTENT
    );
    assert_eq!(app.delete(&carol_url).await.status, StatusCode::NO_CONTENT);
    assert_eq!(app.delete(&carol_url).await.status, StatusCode::NOT_FOUND);
}
