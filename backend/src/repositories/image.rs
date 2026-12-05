use sqlx::{FromRow, PgPool};
use thiserror::Error;

/// Repository-level errors for `images`.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ImageRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Raw row from `images`.
#[derive(Debug, FromRow)]
pub struct ImageRow {
    pub id: String,
    pub file_path: String,
    pub mime_type: String,
}

/// Fetches a single image metadata row by ID.
pub async fn find_by_id(pool: &PgPool, image_id: &str) -> Result<Option<ImageRow>, ImageRepoError> {
    const FIND_IMAGE_BY_ID_SQL: &str = r#"
SELECT id, file_path, mime_type
FROM images
WHERE id = $1
"#;

    tracing::debug!(sql = %FIND_IMAGE_BY_ID_SQL.trim(), %image_id, "executing SQL");
    let row: Option<ImageRow> = sqlx::query_as(FIND_IMAGE_BY_ID_SQL)
        .bind(image_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}
