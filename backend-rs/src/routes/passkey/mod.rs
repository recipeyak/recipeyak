use axum::extract::State;
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use cornucopia::client::Params as _;
use cornucopia::queries::auth::credentials_by_id;
use cornucopia::queries::passkey::{DeletePasskeyParams, delete_passkey, user_passkeys};
use serde::Serialize;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use webauthn_rs::prelude::Uuid;

use crate::AppState;
use crate::auth::passkey::{Ceremony, Registration, expired};
use crate::auth::session::Client;
use crate::db::Db;
use crate::error::{ApiError, OrNotFound};
use crate::extract::user::User;
use crate::extract::{Json, Path};
use crate::routes::auth::passkey::{PasskeyRegistrationParams, PasskeyRegistrationStartResponse};
use crate::routes::session::SessionDevice;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_view, create_view))
        .routes(routes!(start_view))
        .routes(routes!(delete_view))
}

#[derive(Serialize, ToSchema)]
pub struct PasskeyListItem {
    id: i64,
    device: SessionDevice,
    created: DateTime<Utc>,
    #[schema(required)]
    last_used: Option<DateTime<Utc>>,
}

#[utoipa::path(
    get,
    path = "/api/v1/passkeys/",
    operation_id = "PasskeyList",
    responses((status = 200, description = "Successful response.", body = Vec<PasskeyListItem>)),
)]
pub async fn list_view(user: User, db: Db) -> Result<Json<Vec<PasskeyListItem>>, ApiError> {
    let passkeys = user_passkeys()
        .bind(&db, &user.id)
        .all()
        .await?
        .into_iter()
        .map(|passkey| PasskeyListItem {
            id: passkey.id,
            device: SessionDevice::from_user_agent(passkey.user_agent.as_deref()),
            created: passkey.created,
            last_used: passkey.last_used,
        })
        .collect();
    Ok(Json(passkeys))
}

#[utoipa::path(
    post,
    path = "/api/v1/passkeys/start/",
    operation_id = "PasskeyCreateStart",
    responses((status = 200, description = "Successful response.", body = PasskeyRegistrationStartResponse)),
)]
pub async fn start_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
) -> Result<Json<PasskeyRegistrationStartResponse>, ApiError> {
    let email = credentials_by_id()
        .bind(&db, &user.id)
        .opt()
        .await?
        .or_not_found()?
        .email;
    let passkeys = user_passkeys().bind(&db, &user.id).all().await?;
    let user_handle = match passkeys.first() {
        Some(passkey) => Uuid::parse_str(&passkey.user_handle)?,
        None => Uuid::new_v4(),
    };
    let exclude = passkeys
        .into_iter()
        .map(|passkey| passkey.credential_id)
        .collect();
    let (options, registration) =
        Registration::start(&state.config.webauthn, user_handle, &email, exclude)?;
    let ceremony_id = Ceremony::Add {
        user_id: user.id,
        registration,
    }
    .save(&db)
    .await?;
    Ok(Json(PasskeyRegistrationStartResponse {
        ceremony_id,
        options,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/passkeys/",
    operation_id = "PasskeyCreate",
    request_body = PasskeyRegistrationParams,
    responses((status = 204, description = "No content")),
)]
pub async fn create_view(
    State(state): State<AppState>,
    user: User,
    db: Db,
    client: Client,
    Json(params): Json<PasskeyRegistrationParams>,
) -> Result<StatusCode, ApiError> {
    match Ceremony::take(&db, &params.ceremony_id).await? {
        Ceremony::Add {
            user_id,
            registration,
        } if user_id == user.id => {
            registration
                .finish(
                    &db,
                    &state.config.webauthn,
                    user.id,
                    client.user_agent(),
                    &params.credential,
                )
                .await?;
            Ok(StatusCode::NO_CONTENT)
        }
        _ => Err(expired()),
    }
}

#[utoipa::path(
    delete,
    path = "/api/v1/passkeys/{passkey_id}/",
    operation_id = "PasskeyDelete",
    params(("passkey_id" = i64, Path)),
    responses((status = 204, description = "No content")),
)]
pub async fn delete_view(
    user: User,
    db: Db,
    Path(passkey_id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    delete_passkey()
        .params(
            &db,
            &DeletePasskeyParams {
                id: passkey_id,
                user_id: user.id,
            },
        )
        .opt()
        .await?
        .or_not_found()?;
    Ok(StatusCode::NO_CONTENT)
}
