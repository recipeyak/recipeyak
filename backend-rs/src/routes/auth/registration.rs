//! Port of `recipeyak.api.user_create_view`.
//!
//! POST /api/v1/auth/registration/

use axum::extract::State;
use axum_extra::extract::CookieJar;
use cornucopia::client::{GenericClient, Params as _};
use cornucopia::queries::auth::{InsertUserParams, credentials_by_email, insert_user};
use cornucopia::queries::calendar::{InsertCalendarParams, insert_calendar};
use cornucopia::queries::membership::{InsertAdminParams, insert_admin};
use cornucopia::queries::team::insert_team;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::AppState;
use crate::auth::password;
use crate::auth::session::Client;
use crate::error::ApiError;
use crate::extract::Json;
use crate::random::calendar_secret_key;
use crate::routes::user::CurrentUser;
use crate::turnstile::verify_token;

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct UserCreateParams {
    email: String,
    password1: String,
    password2: String,
    turnstile_token: String,
}

#[derive(Serialize, ToSchema)]
pub struct UserCreateResponse {
    user: CurrentUser,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/registration/",
    operation_id = "UserCreate",
    request_body = UserCreateParams,
    responses((status = 200, description = "Successful response.", body = UserCreateResponse)),
)]
pub async fn create_view(
    State(state): State<AppState>,
    client: Client,
    Json(params): Json<UserCreateParams>,
) -> Result<(CookieJar, Json<UserCreateResponse>), ApiError> {
    // Checked out only around queries, as the rest is slow.
    let existing = {
        let db = state.pool.get().await?;
        credentials_by_email()
            .bind(&db, &params.email)
            .opt()
            .await?
    };
    if existing.is_some() {
        return Err(email_taken(&params.email));
    }
    if password::is_too_short(&params.password1) {
        return Err(ApiError::validation(password::TOO_SHORT));
    }
    if params.password1 != params.password2 {
        return Err(ApiError::validation(
            "The two password fields didn't match.",
        ));
    }
    verify_captcha(&state, &client, &params.turnstile_token).await?;
    let password = password::hash(&params.password1).await?;

    let mut db = state.pool.get().await?;
    let tx = db.transaction().await?;
    let user_id = create_account(&tx, &params.email, &password).await?;
    let jar = client.log_in(&tx, &state.config, user_id).await?;
    tx.commit().await?;

    let user = CurrentUser::load(&db, &state.config.storage_url, user_id).await?;
    Ok((jar, Json(UserCreateResponse { user })))
}

pub fn email_taken(email: &str) -> ApiError {
    ApiError::validation(format!(
        "An email/password account is already associated with {email}."
    ))
}

pub async fn verify_captcha(
    state: &AppState,
    client: &Client,
    token: &str,
) -> Result<(), ApiError> {
    if !verify_token(state, token, "signup", client.ip()).await? {
        return Err(ApiError::bad_request(
            "captcha_failed",
            "Captcha verification failed. Please try again.",
        ));
    }
    Ok(())
}

pub async fn create_account(
    db: &impl GenericClient,
    email: &str,
    password: &str,
) -> Result<i32, ApiError> {
    let team_id = insert_team().bind(db, &"Personal").one().await?;
    let calendar_id = insert_calendar()
        .params(
            db,
            &InsertCalendarParams {
                name: "Default",
                team_id,
            },
        )
        .one()
        .await?;
    let user_id = insert_user()
        .params(
            db,
            &InsertUserParams {
                email,
                password,
                schedule_team_id: team_id,
                pinned_calendar_id: calendar_id,
            },
        )
        .opt()
        .await?
        // Another request signed up with it since we checked.
        .ok_or_else(|| email_taken(email))?;
    insert_admin()
        .params(
            db,
            &InsertAdminParams {
                team_id,
                user_id,
                calendar_secret_key: calendar_secret_key(),
            },
        )
        .await?;
    Ok(user_id)
}
