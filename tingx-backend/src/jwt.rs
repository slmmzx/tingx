use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

use axum::{RequestPartsExt, extract::FromRequestParts};
use axum_extra::{
    TypedHeader,
    headers::{Authorization, authorization::Bearer},
};

use http::StatusCode;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation, decode};
use serde::{Deserialize, Serialize};
use serde_with::skip_serializing_none;

use share::ApiError;

static KEYS: LazyLock<Keys> = LazyLock::new(|| {
    let secret = std::env::var("JWT_SECRET").unwrap_or("JWT_SECRET must be set".to_string());
    Keys::new(secret.as_bytes())
});

struct Keys {
    encoding: EncodingKey,
    decoding: DecodingKey,
}

impl Keys {
    fn new(secret: &[u8]) -> Self {
        Self {
            encoding: EncodingKey::from_secret(secret),
            decoding: DecodingKey::from_secret(secret),
        }
    }
}

#[allow(non_snake_case)]
#[skip_serializing_none]
#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub userId: String,
    pub data: Option<HashMap<String, String>>,
}

impl<S> FromRequestParts<S> for Claims
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, &format!("{}", e)))?;
        // Decode the user data
        let mut val = Validation::default();
        val.validate_aud = false;
        val.validate_exp = false;
        val.required_spec_claims = HashSet::new();
        let token_data = decode::<Claims>(bearer.token(), &KEYS.decoding, &val)
            .map_err(|e| ApiError::new(StatusCode::UNAUTHORIZED, &format!("{}", e)))?;

        Ok(token_data.claims)
    }
}

pub fn encoding<T>(t: T) -> anyhow::Result<String>
where
    T: Serialize,
{
    jsonwebtoken::encode(&Header::default(), &t, &KEYS.encoding)
        .map_err(|e| anyhow::format_err!("{}", e))
}
