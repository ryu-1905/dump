use std::{
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};

use sqlx::PgPool;
use thiserror::Error;

use crate::repositories::image::{self as image_repo, ImageRepoError};

/// Domain errors for image metadata and disk file serving.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ImageError {
    #[error("image '{image_id}' not found")]
    NotFound { image_id: String },

    #[error("invalid relative image path '{file_path}'")]
    InvalidPath { file_path: String },

    #[error("image '{image_id}' is unavailable")]
    FileNotFound { image_id: String },

    #[error("failed to read image '{image_id}': {source}")]
    Io {
        image_id: String,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Repo(#[from] ImageRepoError),
}

/// Loaded image payload with weak ETag for HTTP conditional caching.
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

fn strip_weak_prefix(tag: &str) -> &str {
    let trimmed = tag.trim();
    trimmed.strip_prefix("W/").unwrap_or(trimmed)
}

fn etag_matches(header_value: &str, current_etag: &str) -> bool {
    let trimmed = header_value.trim();
    if trimmed == "*" {
        return true;
    }
    let current = strip_weak_prefix(current_etag);
    trimmed
        .split(',')
        .map(strip_weak_prefix)
        .any(|candidate| !candidate.is_empty() && candidate == current)
}

fn resolve_safe_path(storage_dir: &Path, file_path: &str) -> Result<PathBuf, ImageError> {
    if file_path.contains('\\') || file_path.starts_with('/') {
        return Err(ImageError::InvalidPath {
            file_path: file_path.to_string(),
        });
    }

    let rel = Path::new(file_path);
    let mut safe_rel = PathBuf::new();
    for component in rel.components() {
        match component {
            Component::Normal(part) => safe_rel.push(part),
            _ => {
                return Err(ImageError::InvalidPath {
                    file_path: file_path.to_string(),
                });
            }
        }
    }
    if safe_rel.as_os_str().is_empty() {
        return Err(ImageError::InvalidPath {
            file_path: file_path.to_string(),
        });
    }
    Ok(storage_dir.join(safe_rel))
}

fn compute_weak_etag(size: u64, modified: Option<std::time::SystemTime>) -> String {
    let secs = modified
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    format!("W/\"{size}-{secs}\"")
}

/// Checks `If-None-Match` against file metadata ETag before reading image bytes from disk.
pub async fn get_image_file(
    pool: &PgPool,
    storage_dir: &Path,
    image_id: &str,
    if_none_match: Option<&str>,
) -> Result<ImageResult, ImageError> {
    let id = image_id.trim();
    let row = image_repo::find_by_id(pool, id)
        .await?
        .ok_or_else(|| ImageError::NotFound {
            image_id: id.to_string(),
        })?;

    let full_path = resolve_safe_path(storage_dir, &row.file_path)?;

    let canonical_root = tokio::fs::canonicalize(storage_dir)
        .await
        .map_err(|source| ImageError::Io {
            image_id: row.id.clone(),
            source,
        })?;

    let canonical_file = tokio::fs::canonicalize(&full_path).await.map_err(|source| {
        if source.kind() == std::io::ErrorKind::NotFound {
            tracing::error!(image_id = %row.id, path = %full_path.display(), "image file missing on disk");
            ImageError::FileNotFound {
                image_id: row.id.clone(),
            }
        } else {
            ImageError::Io {
                image_id: row.id.clone(),
                source,
            }
        }
    })?;

    if !canonical_file.starts_with(&canonical_root) {
        return Err(ImageError::InvalidPath {
            file_path: row.file_path,
        });
    }

    let meta = tokio::fs::metadata(&canonical_file)
        .await
        .map_err(|source| ImageError::Io {
            image_id: row.id.clone(),
            source,
        })?;
    let etag = compute_weak_etag(meta.len(), meta.modified().ok());

    if if_none_match.is_some_and(|header| etag_matches(header, &etag)) {
        return Ok(ImageResult::NotModified { etag });
    }

    let bytes = tokio::fs::read(&canonical_file).await.map_err(|source| {
        if source.kind() == std::io::ErrorKind::NotFound {
            tracing::error!(image_id = %row.id, "image file disappeared during read");
            ImageError::FileNotFound {
                image_id: row.id.clone(),
            }
        } else {
            ImageError::Io {
                image_id: row.id.clone(),
                source,
            }
        }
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
    fn resolves_valid_relative_image_paths() {
        let root = Path::new("storage/images");
        assert_eq!(
            resolve_safe_path(root, "mb330/q1.webp").unwrap(),
            root.join("mb330").join("q1.webp")
        );
    }

    #[test]
    fn rejects_traversal_absolute_and_backslash_paths() {
        let root = Path::new("storage/images");
        for bad in [
            "",
            ".",
            "..",
            "../secret.png",
            "mb330/../../secret.png",
            "/etc/passwd",
            r"mb330\q1.webp",
            "C:\\Windows\\win.ini",
            "C:foo.png",
        ] {
            assert!(
                matches!(
                    resolve_safe_path(root, bad),
                    Err(ImageError::InvalidPath { .. })
                ),
                "expected InvalidPath for {bad:?}"
            );
        }
    }

    #[test]
    fn computes_weak_etag_and_matches_rfc9110_lists() {
        let etag = compute_weak_etag(1024, Some(UNIX_EPOCH + std::time::Duration::from_secs(42)));
        assert_eq!(etag, "W/\"1024-42\"");
        assert!(etag_matches(&etag, &etag));
        assert!(etag_matches("*", &etag));
        assert!(etag_matches("\"other\", W/\"1024-42\"", &etag));
        assert!(etag_matches("\"1024-42\"", &etag));
        assert!(!etag_matches("\"999-42\"", &etag));
    }
}
