use cornucopia::client::{GenericClient, Params as _};
use cornucopia::queries::passkey::{
    InsertCeremonyParams, InsertPasskeyParams, insert_ceremony, insert_passkey, take_ceremony,
};
use serde::{Deserialize, Serialize};
use webauthn_rs::prelude::{
    CredentialID, DiscoverableAuthentication, PasskeyRegistration, RegisterPublicKeyCredential,
    Uuid, Webauthn, WebauthnError,
};
use webauthn_rs_proto::{PublicKeyCredentialCreationOptions, ResidentKeyRequirement};

use crate::error::ApiError;
use crate::random::random_string;

#[derive(Serialize, Deserialize)]
pub enum Ceremony {
    Login {
        state: DiscoverableAuthentication,
    },
    Signup {
        email: String,
        registration: Registration,
    },
    Add {
        user_id: i32,
        registration: Registration,
    },
}

impl Ceremony {
    pub async fn save(&self, db: &impl GenericClient) -> Result<String, ApiError> {
        let id = random_string(32);
        insert_ceremony()
            .params(
                db,
                &InsertCeremonyParams {
                    id: &id,
                    state: serde_json::to_string(self)?,
                },
            )
            .await?;
        Ok(id)
    }

    pub async fn take(db: &impl GenericClient, id: &str) -> Result<Self, ApiError> {
        let state = take_ceremony()
            .bind(db, &id)
            .opt()
            .await?
            .ok_or_else(expired)?;
        Ok(serde_json::from_str(&state)?)
    }
}

#[derive(Serialize, Deserialize)]
pub struct Registration {
    user_handle: Uuid,
    state: PasskeyRegistration,
}

impl Registration {
    pub fn start(
        webauthn: &Webauthn,
        user_handle: Uuid,
        email: &str,
        exclude: Vec<CredentialID>,
    ) -> Result<(PublicKeyCredentialCreationOptions, Self), ApiError> {
        let (challenge, state) =
            webauthn.start_passkey_registration(user_handle, email, email, Some(exclude))?;
        let mut options = challenge.public_key;
        let selection = options.authenticator_selection.get_or_insert_default();
        selection.resident_key = Some(ResidentKeyRequirement::Required);
        selection.require_resident_key = true;
        Ok((options, Self { user_handle, state }))
    }

    pub async fn finish(
        &self,
        db: &impl GenericClient,
        webauthn: &Webauthn,
        user_id: i32,
        user_agent: Option<&str>,
        credential: &RegisterPublicKeyCredential,
    ) -> Result<(), ApiError> {
        let passkey = webauthn
            .finish_passkey_registration(credential, &self.state)
            .map_err(invalid)?;
        insert_passkey()
            .params(
                db,
                &InsertPasskeyParams {
                    user_id,
                    user_handle: self.user_handle.to_string(),
                    credential_id: passkey.cred_id().as_slice(),
                    credential: serde_json::to_string(&passkey)?,
                    user_agent,
                },
            )
            .opt()
            .await?
            .ok_or_else(|| {
                ApiError::bad_request("passkey_exists", "This passkey is already in use.")
            })?;
        Ok(())
    }
}

pub fn expired() -> ApiError {
    ApiError::bad_request(
        "passkey_expired",
        "The passkey request expired. Please try again.",
    )
}

pub fn invalid(error: WebauthnError) -> ApiError {
    tracing::warn!(%error, "rejected passkey");
    ApiError::bad_request(
        "invalid_passkey",
        "Couldn't verify the passkey. Please try again.",
    )
}
