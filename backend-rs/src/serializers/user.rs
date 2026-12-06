//! `serialize_public_user`, for anyone shown alongside content: note
//! authors, reactors and timeline event creators.

use serde::Serialize;
use url::Url;
use utoipa::ToSchema;

use crate::urls::avatar_url;

#[derive(Serialize, ToSchema)]
pub(crate) struct PublicUser {
    id: i32,
    name: String,
    email: String,
    avatar_url: String,
}

impl PublicUser {
    /// `serialize_public_user`
    pub(crate) fn new(
        storage_url: &Url,
        id: i32,
        name: Option<String>,
        email: String,
        profile_upload_key: Option<&str>,
    ) -> Self {
        Self {
            id,
            avatar_url: avatar_url(storage_url, &email, profile_upload_key),
            name: name
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| email.clone()),
            email,
        }
    }
}
