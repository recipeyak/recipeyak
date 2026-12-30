//! JSON request bodies and responses.
//!
//! Like Django's `Params.parse_raw`, the body is parsed whatever its
//! `Content-Type`, and failures are a `validation_error` rather than axum's
//! plain text 415 or 422.
//!
//! `Trim` and `Nullable` are for fields of request bodies, with `serde_as`.

use std::marker::PhantomData;

use axum::body::Bytes;
use axum::extract::{FromRequest, Request};
use axum::response::{IntoResponse, Response};
use lettre::Address;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_with::de::DeserializeAsWrap;
use serde_with::{DeserializeAs, Same};

use crate::error::ApiError;

pub struct Json<T>(pub T);

impl<T, S> FromRequest<S> for Json<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let body = Bytes::from_request(request, state)
            .await
            .map_err(|err| ApiError::validation(err.body_text()))?;
        serde_json::from_slice(&body).map(Json).map_err(|err| {
            let message = err.to_string();
            let message = if err.is_data() {
                message
                    .strip_suffix(&format!(" at line {} column {}", err.line(), err.column()))
                    .unwrap_or(&message)
            } else {
                &message
            };
            ApiError::validation(message)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Email(Address);

impl Email {
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl<'de> Deserialize<'de> for Email {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        raw.trim()
            .parse::<Address>()
            .map(Self)
            .map_err(|_| serde::de::Error::custom("Enter a valid email address."))
    }
}

impl<T: Serialize> IntoResponse for Json<T> {
    fn into_response(self) -> Response {
        axum::Json(self.0).into_response()
    }
}

/// A string with surrounding whitespace removed, like pydantic's
/// `StringConstraints(strip_whitespace=True)`.
pub struct Trim;

impl<'de> DeserializeAs<'de, String> for Trim {
    fn deserialize_as<D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
        String::deserialize(deserializer).map(|value| value.trim().to_owned())
    }
}

/// For PATCH fields that `null` clears. With `#[serde(default)]` on an
/// `Option<Option<T>>`, a missing field is `None` and `null` is `Some(None)`,
/// where serde would make both `None`. `U` is how to read the `T`.
pub struct Nullable<U = Same>(PhantomData<U>);

impl<'de, T, U> DeserializeAs<'de, Option<Option<T>>> for Nullable<U>
where
    U: DeserializeAs<'de, T>,
{
    fn deserialize_as<D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Option<T>>, D::Error> {
        let value = Option::<DeserializeAsWrap<T, U>>::deserialize(deserializer)?;
        Ok(Some(value.map(DeserializeAsWrap::into_inner)))
    }
}

#[cfg(test)]
mod tests {
    use serde_with::serde_as;

    use super::*;

    #[serde_as]
    #[derive(Debug, PartialEq, Deserialize)]
    struct Patch {
        #[serde(default)]
        #[serde_as(as = "Nullable<Trim>")]
        name: Option<Option<String>>,
        #[serde(default)]
        #[serde_as(as = "Nullable<Vec<Trim>>")]
        tags: Option<Option<Vec<String>>>,
        #[serde(default)]
        #[serde_as(as = "Nullable")]
        count: Option<Option<i32>>,
    }

    #[test]
    fn nullable_tells_null_from_missing() {
        let parse = |body| serde_json::from_str::<Patch>(body).unwrap();
        assert_eq!(
            parse("{}"),
            Patch {
                name: None,
                tags: None,
                count: None
            }
        );
        assert_eq!(
            parse(r#"{"name": null, "tags": null, "count": null}"#),
            Patch {
                name: Some(None),
                tags: Some(None),
                count: Some(None)
            }
        );
        assert_eq!(
            parse(r#"{"name": " a b ", "tags": [" c", "d "], "count": 1}"#),
            Patch {
                name: Some(Some("a b".into())),
                tags: Some(Some(vec!["c".into(), "d".into()])),
                count: Some(Some(1))
            }
        );
    }
}
