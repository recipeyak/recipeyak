//! PATCH and DELETE /api/v1/user/, and DELETE /api/v1/sessions/ and
//! /api/v1/sessions/{session_id}/

use crate::common::{
    Setup, TestDb, add_member, count, create_account, create_recipe, create_user, execute,
    fill_recipe, insert_note, insert_upload, login, query_one, setup, sha256_hex,
};
use axum::http::{StatusCode, header};
use serde_json::{Value, json};

async fn insert_session(db: &TestDb, key: &str, user_id: i32) {
    let key_hash = sha256_hex(key);
    execute(
        db,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity, user_id)
         VALUES ($1, '', now() + interval '1 day', now(), $2)",
        &[&key_hash, &user_id],
    )
    .await;
}

#[tokio::test]
async fn updates_only_given_fields() {
    let Setup { account, app, .. } = setup().await;
    let before = app.get("/api/v1/user/").await.json();

    let response = app
        .patch(
            "/api/v1/user/",
            json!({"name": "Alice", "theme_night": "dark_dimmed"}),
        )
        .await;

    let mut expected = before;
    expected["name"] = json!("Alice");
    expected["theme_night"] = json!("dark_dimmed");
    assert_eq!(response.json(), expected);

    let response = app
        .patch(
            "/api/v1/user/",
            json!({
                "theme_day": "solarized",
                "theme_mode": "sync_with_system",
                "schedule_team": account.team_id,
            }),
        )
        .await;
    let body = response.json();
    assert_eq!(body["name"], "Alice");
    assert_eq!(body["email"], "alice@example.com");
    assert_eq!(body["theme_day"], "solarized");
    assert_eq!(body["theme_mode"], "sync_with_system");
    assert_eq!(body["schedule_team"], account.team_id);
    assert_eq!(app.get("/api/v1/user/").await.json(), body);
}

#[tokio::test]
async fn rejects_direct_email_and_non_member_team_updates() {
    let Setup { db, app, .. } = setup().await;
    let other = create_account(&db, "bob@example.com").await;

    let email_response = app
        .patch("/api/v1/user/", json!({"email": "new@example.com"}))
        .await;
    assert_eq!(email_response.status, StatusCode::BAD_REQUEST);
    assert_eq!(email_response.json()["error"]["code"], "validation_error");

    for team_id in [other.team_id, 999_999] {
        let team_response = app
            .patch("/api/v1/user/", json!({"schedule_team": team_id}))
            .await;
        assert_eq!(team_response.status, StatusCode::NOT_FOUND, "{team_id}");
    }
}

#[tokio::test]
async fn rejects_unknown_theme() {
    let Setup { app, .. } = setup().await;

    let response = app
        .patch("/api/v1/user/", json!({"theme_day": "neon"}))
        .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json()["error"]["code"], "validation_error");
}

#[tokio::test]
async fn deletes_user_and_what_cascades_from_them() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;
    add_member(&db, account.team_id, bob).await;
    login(&db, bob).await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    fill_recipe(&db, &account, recipe_id).await;
    insert_note(&db, recipe_id, bob, "Bob's").await;
    let upload_id = insert_upload(&db, account.user_id, "avatar.jpg").await;
    execute(
        &db,
        "UPDATE core_upload SET profile_id = $2, scraped_by_id = $2 WHERE id = $1",
        &[&upload_id, &account.user_id],
    )
    .await;
    execute(
        &db,
        "UPDATE core_myuser SET profile_upload_id = $2 WHERE id = $1",
        &[&account.user_id, &upload_id],
    )
    .await;
    app.post(
        &format!("/api/v1/t/{}/invites/", account.team_id),
        json!({"emails": ["carol@example.com"], "level": "admin"}),
    )
    .await;
    app.post(
        "/api/v1/auth/password/reset/",
        json!({"email": "alice@example.com"}),
    )
    .await;
    execute(
        &db,
        "INSERT INTO email_change_token (token_hash, user_id, current_email, new_email, expires)
         VALUES (sha256('token'), $1, 'alice@example.com', 'new@example.com', now() + interval '1 hour')",
        &[&account.user_id],
    )
    .await;

    let response = app.delete("/api/v1/user/").await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let cookie = response.headers[header::SET_COOKIE].to_str().unwrap();
    assert!(cookie.starts_with("sessionid=;"), "{cookie}");
    assert!(cookie.contains("Path=/"), "{cookie}");
    assert!(cookie.contains("Max-Age=0"), "{cookie}");
    for (table, expected) in [
        // Bob and Carol, who was invited.
        ("core_myuser", 2),
        ("core_membership", 2),
        // Bob's session and note.
        ("user_sessions_session", 1),
        ("password_reset_token", 0),
        ("email_change_token", 0),
        ("core_note", 1),
        ("core_invite", 0),
        ("core_reaction", 0),
        ("note_historical", 0),
        ("core_scheduledrecipe", 0),
        ("schedule_event", 0),
        ("timeline_event", 0),
        ("recipe_view", 0),
        ("core_recipechange", 0),
        // The team's, so kept.
        ("core_team", 1),
        ("core_recipe", 1),
        ("core_ingredient", 1),
        ("recipe_historical", 1),
        ("recipe_favorite", 1),
        ("core_upload", 3),
    ] {
        let remaining = count(&db, &format!("SELECT count(*) FROM {table}"), &[]).await;
        assert_eq!(remaining, expected, "{table}");
    }
    let row = query_one(
        &db,
        "SELECT
            (SELECT count(*) FROM core_upload
             WHERE num_nonnulls(created_by_id, scraped_by_id, profile_id, note_id) > 0),
            (SELECT count(*) FROM recipe_historical WHERE actor_id IS NOT NULL),
            (SELECT count(*) FROM core_upload WHERE recipe_id IS NOT NULL)",
        &[],
    )
    .await;
    assert_eq!(
        (
            row.get::<_, i64>(0),
            row.get::<_, i64>(1),
            row.get::<_, i64>(2)
        ),
        (0, 0, 1)
    );
    assert_eq!(app.get("/api/v1/user/").await.status, StatusCode::FORBIDDEN);
}

fn session_id(sessions: &Value, current: bool) -> String {
    let session = sessions
        .as_array()
        .unwrap()
        .iter()
        .find(|session| session["current"] == current);
    session.unwrap()["id"].as_str().unwrap().to_owned()
}

#[tokio::test]
async fn deletes_own_sessions_only() {
    let Setup { db, account, app } = setup().await;
    let bob = create_user(&db, "bob@example.com").await;
    let bob_key = login(&db, bob).await;
    for key in ["phone", "laptop"] {
        insert_session(&db, key, account.user_id).await;
    }
    execute(
        &db,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, last_activity, user_id)
         VALUES ('legacysessionkey', '', now() + interval '1 day', now(), $1)",
        &[&account.user_id],
    )
    .await;

    let phone_id = sha256_hex(&format!("session-id:{}", sha256_hex("phone")));
    let legacy_id = sha256_hex(&format!("session-id:{}", sha256_hex("legacysessionkey")));
    let bob_app = app.with_session(&bob_key);
    let bob_id = session_id(&bob_app.get("/api/v1/sessions/").await.json(), true);
    let response = app.delete(&format!("/api/v1/sessions/{phone_id}/")).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let response = app.delete(&format!("/api/v1/sessions/{legacy_id}/")).await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    for id in [&phone_id, &bob_id] {
        let response = app.delete(&format!("/api/v1/sessions/{id}/")).await;
        assert_eq!(response.status, StatusCode::NOT_FOUND, "{id}");
    }

    // All but the current one.
    let response = app.delete("/api/v1/sessions/").await;
    assert_eq!(response.status, StatusCode::NO_CONTENT);
    let sessions = app.get("/api/v1/sessions/").await.json();
    assert_eq!(sessions.as_array().unwrap().len(), 1, "{sessions}");
    assert_eq!(sessions[0]["current"], true);
    assert_eq!(bob_app.get("/api/v1/user/").await.status, StatusCode::OK);
}
