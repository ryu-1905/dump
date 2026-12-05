use sqlx::PgPool;
use thiserror::Error;

use crate::repositories::image::{self as image_repo, ImageRepoError};

/// Domain errors for database-backed image serving.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ImageError {
    #[error("image '{image_id}' not found")]
    NotFound { image_id: String },

    #[error("image '{image_id}' bytes are unavailable")]
    FileNotFound { image_id: String },

    #[error(transparent)]
    Repo(#[from] ImageRepoError),
}

/// Loaded image payload with strong SHA-256 ETag for HTTP conditional caching.
#[derive(Debug)]
pub struct ImagePayload {
    pub bytes: Vec<u8>,
    pub mime_type: String,
    pub etag: String,
}

/// Result of resolving an image request against `If-None-Match`.
#[derive(Debug)]
pub enum ImageResult {
    NotModified { etag: String },
    Ok(ImagePayload),
}

fn strip_etag_quotes(tag: &str) -> &str {
    let trimmed = tag.trim();
    let without_weak = trimmed.strip_prefix("W/").unwrap_or(trimmed).trim();
    without_weak
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .unwrap_or(without_weak)
}

fn parse_if_none_match_candidate(header_value: &str) -> Option<&str> {
    let trimmed = header_value.trim();
    if trimmed.is_empty() || trimmed == "*" || trimmed.contains(',') {
        return None;
    }
    let hex = strip_etag_quotes(trimmed);
    (!hex.is_empty() && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hex)
}

fn etag_matches(header_value: &str, current_etag: &str) -> bool {
    let trimmed = header_value.trim();
    if trimmed == "*" {
        return true;
    }
    let current = strip_etag_quotes(current_etag);
    trimmed
        .split(',')
        .map(strip_etag_quotes)
        .any(|candidate| !candidate.is_empty() && candidate == current)
}

/// Loads an image from PostgreSQL (`images.data` + `images.sha256`), skipping `BYTEA` transfer on `304 Not Modified`.
pub async fn get_image_file(
    pool: &PgPool,
    image_id: &str,
    if_none_match: Option<&str>,
) -> Result<ImageResult, ImageError> {
    let id = image_id.trim();
    let candidate_sha256 = if_none_match.and_then(parse_if_none_match_candidate);

    let row = image_repo::find_by_id(pool, id, candidate_sha256)
        .await?
        .ok_or_else(|| ImageError::NotFound {
            image_id: id.to_string(),
        })?;

    let sha256 = row.sha256.ok_or_else(|| ImageError::FileNotFound {
        image_id: row.id.clone(),
    })?;
    let etag = format!("\"{sha256}\"");

    if if_none_match.is_some_and(|header| etag_matches(header, &etag)) {
        return Ok(ImageResult::NotModified { etag });
    }

    let bytes = row
        .data
        .filter(|b| !b.is_empty())
        .ok_or_else(|| ImageError::FileNotFound {
            image_id: row.id.clone(),
        })?;

    Ok(ImageResult::Ok(ImagePayload {
        bytes,
        mime_type: row.mime_type,
        etag,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_single_if_none_match_sha256_candidate() {
        let hash = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(
            parse_if_none_match_candidate(&format!("\"{hash}\"")),
            Some(hash)
        );
        assert_eq!(
            parse_if_none_match_candidate(&format!("W/\"{hash}\"")),
            Some(hash)
        );
        assert_eq!(parse_if_none_match_candidate("*"), None);
        assert_eq!(parse_if_none_match_candidate("\"abc\", \"def\""), None);
        assert_eq!(parse_if_none_match_candidate("\"not-hex!\""), None);
    }

    #[test]
    fn matches_strong_weak_and_list_etags() {
        let etag = "\"abcdef1234\"";
        assert!(etag_matches(etag, etag));
        assert!(etag_matches("W/\"abcdef1234\"", etag));
        assert!(etag_matches("*", etag));
        assert!(etag_matches("\"other\", \"abcdef1234\"", etag));
        assert!(!etag_matches("\"999999\"", etag));
    }
}
