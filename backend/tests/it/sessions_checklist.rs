//! GET /api/v1/sessions/ and /api/v1/cook-checklist/{recipe_id}/

use crate::common::{Setup, create_account, create_recipe, execute, insert, setup, sha256_hex};
use serde_json::json;

#[tokio::test]
async fn lists_unexpired_sessions_newest_first() {
    let Setup { db, account, app } = setup().await;
    let phone_hash = sha256_hex("phone");
    let expired_hash = sha256_hex("expired");
    execute(
        &db,
        "INSERT INTO user_sessions_session (session_key, session_data, expire_date, user_agent, last_activity, ip, user_id)
         VALUES
            ($2, '', now() + interval '1 day', 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) Safari/604.1', now() + interval '1 hour', '10.0.0.1', $1),
            ('legacytablet', '', now() + interval '1 day', 'Firefox', now() + interval '30 minutes', NULL, $1),
            ($3, '', now() - interval '1 day', 'Firefox', now() + interval '2 hours', NULL, $1)",
        &[&account.user_id, &phone_hash, &expired_hash],
    )
    .await;

    let body = app.get("/api/v1/sessions/").await.json();

    let sessions = body.as_array().unwrap();
    assert_eq!(sessions.len(), 3);
    assert_ne!(sessions[0]["id"], phone_hash);
    assert_eq!(
        sessions[0]["id"],
        sha256_hex(&format!("session-id:{phone_hash}"))
    );
    assert_eq!(
        sessions[0]["device"],
        json!({"kind": "mobile", "os": "iPhone", "browser": "Safari"})
    );
    assert_eq!(sessions[0]["ip"], "10.0.0.1");
    assert_eq!(sessions[0]["current"], false);
    assert_eq!(
        sessions[1]["id"],
        sha256_hex(&format!("session-id:{}", sha256_hex("legacytablet")))
    );
    assert_eq!(sessions[1]["current"], false);
    assert_eq!(
        sessions[2]["device"],
        json!({"kind": null, "os": null, "browser": null})
    );
    assert_eq!(sessions[2]["ip"], json!(null));
    assert_eq!(sessions[2]["current"], true);
}

#[tokio::test]
async fn cook_checklist_is_checks_by_ingredient_for_team_recipes() {
    let Setup { db, account, app } = setup().await;
    let recipe_id = create_recipe(&db, account.team_id, "Pancakes").await;
    let mut expected = serde_json::Map::new();
    for (name, position, checked) in [("flour", "a", true), ("eggs", "b", false)] {
        let ingredient_id = insert(
            &db,
            "INSERT INTO core_ingredient (recipe_id, quantity, name, description, position, optional, created, modified)
             VALUES ($1, '1', $2, '', $3, false, now(), now()) RETURNING id",
            &[&recipe_id, &name, &position],
        )
        .await;
        execute(
            &db,
            "INSERT INTO recipe_cook_checklist_check (recipe_id, ingredient_id, checked, created, modified)
             VALUES ($1, $2, $3, now(), now())",
            &[&recipe_id, &ingredient_id, &checked],
        )
        .await;
        expected.insert(ingredient_id.to_string(), json!(checked));
    }
    let other = create_account(&db, "bob@example.com").await;
    let other_recipe = create_recipe(&db, other.team_id, "Secret").await;

    let body = app
        .get(&format!("/api/v1/cook-checklist/{recipe_id}/"))
        .await
        .json();
    assert_eq!(body, json!(expected));

    let body = app
        .get(&format!("/api/v1/cook-checklist/{other_recipe}/"))
        .await
        .json();
    assert_eq!(body, json!({}));
}
