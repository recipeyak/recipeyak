use axum::extract::State;
use axum_extra::extract::CookieJar;
use cornucopia::client::Params as _;
use cornucopia::queries::auth::{credentials_by_email, delete_reset_tokens};
use cornucopia::queries::passkey::{
    UpdatePasskeyUsedParams, passkey_by_credential_id, update_passkey_used,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use webauthn_rs::prelude::{Passkey, PublicKeyCredential, RegisterPublicKeyCredential, Uuid};
use webauthn_rs_proto::{PublicKeyCredentialCreationOptions, PublicKeyCredentialRequestOptions};

use super::login::UserLoginResponse;
use super::registration::{create_account, email_taken, verify_captcha};
use crate::AppState;
use crate::auth::passkey::{Ceremony, Registration, expired, invalid};
use crate::auth::session::Client;
use crate::db::Db;
use crate::error::ApiError;
use crate::extract::Json;
use crate::random::random_string;
use crate::routes::user::CurrentUser;

#[derive(Serialize, ToSchema)]
pub struct PasskeyLoginStartResponse {
    ceremony_id: String,
    #[schema(value_type = Object)]
    options: PublicKeyCredentialRequestOptions,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PasskeyLoginParams {
    ceremony_id: String,
    #[schema(value_type = Object)]
    credential: PublicKeyCredential,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PasskeySignupStartParams {
    email: String,
    turnstile_token: String,
}

#[derive(Serialize, ToSchema)]
pub struct PasskeyRegistrationStartResponse {
    pub ceremony_id: String,
    #[schema(value_type = Object)]
    pub options: PublicKeyCredentialCreationOptions,
}

#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct PasskeyRegistrationParams {
    pub ceremony_id: String,
    #[schema(value_type = Object)]
    pub credential: RegisterPublicKeyCredential,
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkey/login/start/",
    operation_id = "PasskeyLoginStart",
    responses((status = 200, description = "Successful response.", body = PasskeyLoginStartResponse)),
)]
pub async fn login_start_view(
    State(state): State<AppState>,
    db: Db,
) -> Result<Json<PasskeyLoginStartResponse>, ApiError> {
    let (challenge, login) = state.config.webauthn.start_discoverable_authentication()?;
    let ceremony_id = Ceremony::Login { state: login }.save(&db).await?;
    Ok(Json(PasskeyLoginStartResponse {
        ceremony_id,
        options: challenge.public_key,
    }))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkey/login/",
    operation_id = "PasskeyLogin",
    request_body = PasskeyLoginParams,
    responses((status = 200, description = "Successful response.", body = UserLoginResponse)),
)]
pub async fn login_view(
    State(state): State<AppState>,
    mut db: Db,
    client: Client,
    Json(params): Json<PasskeyLoginParams>,
) -> Result<(CookieJar, Json<UserLoginResponse>), ApiError> {
    let Ceremony::Login { state: login } = Ceremony::take(&db, &params.ceremony_id).await? else {
        return Err(expired());
    };
    let webauthn = &state.config.webauthn;
    let (user_handle, credential_id) = webauthn
        .identify_discoverable_authentication(&params.credential)
        .map_err(invalid)?;

    let tx = db.transaction().await?;
    let row = passkey_by_credential_id()
        .bind(&tx, &credential_id)
        .opt()
        .await?
        .filter(|row| row.user_handle == user_handle.to_string())
        .ok_or_else(|| {
            ApiError::bad_request(
                "unknown_passkey",
                "This passkey isn't connected to an account anymore.",
            )
        })?;
    let mut passkey: Passkey = serde_json::from_str(&row.credential)?;
    let result = webauthn
        .finish_discoverable_authentication_v2(&params.credential, login, &passkey)
        .map_err(invalid)?;
    passkey.update_credential(&result);
    update_passkey_used()
        .params(
            &tx,
            &UpdatePasskeyUsedParams {
                credential: serde_json::to_string(&passkey)?,
                id: row.id,
            },
        )
        .await?;
    delete_reset_tokens().bind(&tx, &row.user_id).await?;
    let jar = client.log_in(&tx, &state.config, row.user_id).await?;
    tx.commit().await?;

    let user = CurrentUser::load(&db, &state.config.storage_url, row.user_id).await?;
    Ok((jar, Json(UserLoginResponse { user })))
}

#[utoipa::path(
    post,
    path = "/api/v1/auth/passkey/registration/start/",
    operation_id = "PasskeySignupStart",
    request_body = PasskeySignupStartParams,
    responses((status = 200, description = "Successful response.", body = PasskeyRegistrationStartResponse)),
)]
pub async fn signup_start_view(
    State(state): State<AppState>,
    client: Client,
    Json(params): Json<PasskeySignupStartParams>,
) -> Result<Json<PasskeyRegistrationStartResponse>, ApiError> {
    let email = params.email.trim();
    if !email.contains('@') {
        return Err(ApiError::validation("Enter a valid email address."));
    }
    let existing = {
        let db = state.pool.get().await?;
        credentials_by_email().bind(&db, &email).opt().await?
    };
    if existing.is_some() {
        return Err(email_taken(email));
    }
    verify_captcha(&state, &client, &params.turnstile_token).await?;

    let (options, registration) =
        Registration::start(&state.config.webauthn, Uuid::new_v4(), email, Vec::new())?;
    let db = state.pool.get().await?;
    let ceremony_id = Ceremony::Signup {
        email: email.to_owned(),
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
    path = "/api/v1/auth/passkey/registration/",
    operation_id = "PasskeySignup",
    request_body = PasskeyRegistrationParams,
    responses((status = 200, description = "Successful response.", body = UserLoginResponse)),
)]
pub async fn signup_view(
    State(state): State<AppState>,
    mut db: Db,
    client: Client,
    Json(params): Json<PasskeyRegistrationParams>,
) -> Result<(CookieJar, Json<UserLoginResponse>), ApiError> {
    let Ceremony::Signup {
        email,
        registration,
    } = Ceremony::take(&db, &params.ceremony_id).await?
    else {
        return Err(expired());
    };

    let tx = db.transaction().await?;
    let unusable_password = format!("!{}", random_string(40));
    let user_id = create_account(&tx, &email, &unusable_password).await?;
    registration
        .finish(
            &tx,
            &state.config.webauthn,
            user_id,
            client.user_agent(),
            &params.credential,
        )
        .await?;
    let jar = client.log_in(&tx, &state.config, user_id).await?;
    tx.commit().await?;

    let user = CurrentUser::load(&db, &state.config.storage_url, user_id).await?;
    Ok((jar, Json(UserLoginResponse { user })))
}
