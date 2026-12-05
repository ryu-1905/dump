use sqlx::{FromRow, PgPool};
use thiserror::Error;

/// Repository-level errors for `images`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ImageRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Raw image row from `images` (omits `data` when `If-None-Match` matches `sha256`).
#[derive(Debug, FromRow)]
pub struct ImageRow {
    pub id: String,
    pub mime_type: String,
    pub sha256: Option<String>,
    pub data: Option<Vec<u8>>,
}

/// Fetches image metadata and bytes by ID, skipping `data` when `skip_data_if_sha256` matches.
pub async fn find_by_id(
    pool: &PgPool,
    image_id: &str,
    skip_data_if_sha256: Option<&str>,
) -> Result<Option<ImageRow>, ImageRepoError> {
    const FIND_IMAGE_BY_ID_SQL: &str = r#"
SELECT
    id,
    mime_type,
    sha256,
    CASE
        WHEN $2::text IS NOT NULL AND sha256 = $2 THEN NULL
        ELSE data
    END AS data
FROM images
WHERE id = $1
"#;

    tracing::debug!(
        sql = %FIND_IMAGE_BY_ID_SQL.trim(),
        %image_id,
        has_etag_candidate = skip_data_if_sha256.is_some(),
        "executing SQL"
    );
    let row: Option<ImageRow> = sqlx::query_as(FIND_IMAGE_BY_ID_SQL)
        .bind(image_id)
        .bind(skip_data_if_sha256)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(
        found = row.is_some(),
        byte_len = row.as_ref().and_then(|r| r.data.as_ref()).map(Vec::len),
        "SQL result"
    );
    Ok(row)
}
