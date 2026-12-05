use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, HeaderName, request::Parts},
};
use thiserror::Error;

use crate::routes::error::ApiError;

pub const CLIENT_ID_HEADER: HeaderName = HeaderName::from_static("x-client-id");

/// Validation errors for `X-Client-Id` headers and client ID strings.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientIdError {
    #[error("invalid X-Client-Id header encoding")]
    InvalidEncoding,

    #[error("missing X-Client-Id header")]
    MissingHeader,

    #[error("duplicate X-Client-Id headers are not allowed")]
    DuplicateHeader,

    #[error("client ID must be between 3 and 64 characters, got {len}")]
    InvalidLength { len: usize },

    #[error("client ID may only contain ASCII letters, numbers, '-' and '_'")]
    InvalidCharacters,
}

/// Validates a client ID (`3..=64` ASCII alphanumeric, `-`, or `_` characters).
pub fn validate_client_id(raw: &str) -> Result<String, ClientIdError> {
    let trimmed = raw.trim();
    let char_count = trimmed.chars().count();
    if !(3..=64).contains(&char_count) {
        return Err(ClientIdError::InvalidLength { len: char_count });
    }
    if !trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(ClientIdError::InvalidCharacters);
    }
    Ok(trimmed.to_string())
}

/// Parses and validates the required `X-Client-Id` header.
pub fn parse_client_id(headers: &HeaderMap) -> Result<String, ClientIdError> {
    let mut values = headers.get_all(&CLIENT_ID_HEADER).iter();
    let Some(first) = values.next() else {
        return Err(ClientIdError::MissingHeader);
    };
    if values.next().is_some() {
        return Err(ClientIdError::DuplicateHeader);
    }

    let raw = first
        .to_str()
        .map_err(|_| ClientIdError::InvalidEncoding)?
        .trim();

    if raw.is_empty() {
        return Err(ClientIdError::MissingHeader);
    }

    validate_client_id(raw)
}

/// Axum extractor for a required, validated `X-Client-Id` header.
#[derive(Debug, Clone)]
pub struct ClientId(pub String);

impl<S> FromRequestParts<S> for ClientId
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(parse_client_id(&parts.headers)?))
    }
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    #[test]
    fn validates_client_id_boundaries() {
        assert_eq!(
            validate_client_id("  abc_123-XYZ  ").unwrap(),
            "abc_123-XYZ"
        );
        assert!(validate_client_id(&"a".repeat(64)).is_ok());

        assert!(matches!(
            validate_client_id("ab"),
            Err(ClientIdError::InvalidLength { len: 2 })
        ));
        assert!(matches!(
            validate_client_id(&"a".repeat(65)),
            Err(ClientIdError::InvalidLength { len: 65 })
        ));
        assert!(matches!(
            validate_client_id("abc$123"),
            Err(ClientIdError::InvalidCharacters)
        ));
        assert!(matches!(
            validate_client_id("ab\u{00e9}"),
            Err(ClientIdError::InvalidCharacters)
        ));
    }

    #[test]
    fn parses_headers_and_rejects_duplicates() {
        let empty = HeaderMap::new();
        assert!(matches!(
            parse_client_id(&empty),
            Err(ClientIdError::MissingHeader)
        ));

        let mut blank = HeaderMap::new();
        blank.insert(CLIENT_ID_HEADER, HeaderValue::from_static("   "));
        assert!(matches!(
            parse_client_id(&blank),
            Err(ClientIdError::MissingHeader)
        ));

        let mut dup = HeaderMap::new();
        dup.append(CLIENT_ID_HEADER, HeaderValue::from_static("client-1"));
        dup.append(CLIENT_ID_HEADER, HeaderValue::from_static("client-2"));
        assert!(matches!(
            parse_client_id(&dup),
            Err(ClientIdError::DuplicateHeader)
        ));

        let mut non_utf8 = HeaderMap::new();
        non_utf8.insert(CLIENT_ID_HEADER, HeaderValue::from_bytes(&[0xff]).unwrap());
        assert!(matches!(
            parse_client_id(&non_utf8),
            Err(ClientIdError::InvalidEncoding)
        ));

        let mut valid = HeaderMap::new();
        valid.insert(CLIENT_ID_HEADER, HeaderValue::from_static("client_01"));
        assert_eq!(parse_client_id(&valid).unwrap(), "client_01");
    }
}
