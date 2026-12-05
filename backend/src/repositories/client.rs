use sqlx::{PgConnection, PgPool};
use thiserror::Error;

/// Repository-level errors for `clients` table operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientRepoError {
    #[error("client ID '{client_id}' already exists")]
    AlreadyExists { client_id: String },

    #[error("client ID '{client_id}' not found")]
    NotFound { client_id: String },

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Generates and inserts a new UUID v4 client ID into `clients`, returning it if no collision occurred.
pub async fn insert_generated(pool: &PgPool) -> Result<Option<String>, ClientRepoError> {
    const REGISTER_GENERATED_CLIENT_SQL: &str = r#"
INSERT INTO clients (id)
VALUES (gen_random_uuid()::text)
ON CONFLICT (id) DO NOTHING
RETURNING id
"#;

    tracing::debug!(sql = %REGISTER_GENERATED_CLIENT_SQL.trim(), "executing SQL");
    let id = sqlx::query_scalar::<_, String>(REGISTER_GENERATED_CLIENT_SQL)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(?id, "SQL result");
    Ok(id)
}

/// Locks `clients` rows for `id_a` and `id_b` in deterministic ID order to prevent deadlocks.
pub async fn lock_clients_for_update(
    conn: &mut PgConnection,
    id_a: &str,
    id_b: &str,
) -> Result<Vec<String>, ClientRepoError> {
    const LOCK_CLIENTS_FOR_UPDATE_SQL: &str = r#"
SELECT id
FROM clients
WHERE id IN ($1, $2)
ORDER BY id ASC
FOR UPDATE
"#;

    tracing::debug!(sql = %LOCK_CLIENTS_FOR_UPDATE_SQL.trim(), %id_a, %id_b, "executing SQL");
    let ids = sqlx::query_scalar::<_, String>(LOCK_CLIENTS_FOR_UPDATE_SQL)
        .bind(id_a)
        .bind(id_b)
        .fetch_all(conn)
        .await?;
    tracing::debug!(locked_count = ids.len(), "SQL result");
    Ok(ids)
}

/// Checks whether `client_id` exists in `clients`.
pub async fn exists(pool: &PgPool, client_id: &str) -> Result<bool, ClientRepoError> {
    const CHECK_CLIENT_EXISTS_SQL: &str = r#"
SELECT EXISTS(SELECT 1 FROM clients WHERE id = $1)
"#;

    tracing::debug!(sql = %CHECK_CLIENT_EXISTS_SQL.trim(), %client_id, "executing SQL");
    let exists: bool = sqlx::query_scalar(CHECK_CLIENT_EXISTS_SQL)
        .bind(client_id)
        .fetch_one(pool)
        .await?;
    tracing::debug!(exists, "SQL result");
    Ok(exists)
}

/// Renames `old_client_id` to `new_client_id`, failing with `NotFound` if `old_client_id` is absent or `AlreadyExists` on collision.
pub async fn rename(
    pool: &PgPool,
    old_client_id: &str,
    new_client_id: &str,
) -> Result<(), ClientRepoError> {
    const UPDATE_CLIENT_ID_SQL: &str = r#"
UPDATE clients
SET id = $1, updated_at = NOW()
WHERE id = $2
"#;

    tracing::debug!(sql = %UPDATE_CLIENT_ID_SQL.trim(), %new_client_id, %old_client_id, "executing SQL");
    let result = sqlx::query(UPDATE_CLIENT_ID_SQL)
        .bind(new_client_id)
        .bind(old_client_id)
        .execute(pool)
        .await
        .map_err(|err| map_unique_conflict(err, new_client_id))?;
    tracing::debug!(rows_affected = result.rows_affected(), "SQL result");

    if result.rows_affected() == 0 {
        return Err(ClientRepoError::NotFound {
            client_id: old_client_id.to_string(),
        });
    }

    Ok(())
}

/// Copies answers for questions `to_client_id` has not answered yet from `from_client_id`.
pub async fn transfer_answers(
    conn: &mut PgConnection,
    from_client_id: &str,
    to_client_id: &str,
) -> Result<(), ClientRepoError> {
    const TRANSFER_ANSWERS_SQL: &str = r#"
INSERT INTO client_answers (
    client_id, question_id, submitted_answer, earned_points, is_correct, answered_at
)
SELECT
    $2, question_id, submitted_answer, earned_points, is_correct, answered_at
FROM client_answers
WHERE client_id = $1
ON CONFLICT (client_id, question_id) DO NOTHING
"#;

    tracing::debug!(sql = %TRANSFER_ANSWERS_SQL.trim(), %from_client_id, %to_client_id, "executing SQL");
    let res = sqlx::query(TRANSFER_ANSWERS_SQL)
        .bind(from_client_id)
        .bind(to_client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Copies review flags for questions `to_client_id` has not flagged yet from `from_client_id`.
pub async fn transfer_flags(
    conn: &mut PgConnection,
    from_client_id: &str,
    to_client_id: &str,
) -> Result<(), ClientRepoError> {
    const TRANSFER_FLAGS_SQL: &str = r#"
INSERT INTO client_question_flags (client_id, question_id, flagged_at)
SELECT $2, question_id, flagged_at
FROM client_question_flags
WHERE client_id = $1
ON CONFLICT (client_id, question_id) DO NOTHING
"#;

    tracing::debug!(sql = %TRANSFER_FLAGS_SQL.trim(), %from_client_id, %to_client_id, "executing SQL");
    let res = sqlx::query(TRANSFER_FLAGS_SQL)
        .bind(from_client_id)
        .bind(to_client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Copies exam progress for exams `to_client_id` has not started yet from `from_client_id`.
pub async fn transfer_progress(
    conn: &mut PgConnection,
    from_client_id: &str,
    to_client_id: &str,
) -> Result<(), ClientRepoError> {
    const TRANSFER_PROGRESS_SQL: &str = r#"
INSERT INTO client_exam_progress (client_id, exam_id, last_question_id, updated_at)
SELECT $2, exam_id, last_question_id, updated_at
FROM client_exam_progress
WHERE client_id = $1
ON CONFLICT (client_id, exam_id) DO NOTHING
"#;

    tracing::debug!(sql = %TRANSFER_PROGRESS_SQL.trim(), %from_client_id, %to_client_id, "executing SQL");
    let res = sqlx::query(TRANSFER_PROGRESS_SQL)
        .bind(from_client_id)
        .bind(to_client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Reassigns all `question_notes` from `from_client_id` to `to_client_id`.
pub async fn transfer_notes(
    conn: &mut PgConnection,
    from_client_id: &str,
    to_client_id: &str,
) -> Result<(), ClientRepoError> {
    const TRANSFER_NOTES_SQL: &str = r#"
UPDATE question_notes
SET client_id = $2
WHERE client_id = $1
"#;

    tracing::debug!(sql = %TRANSFER_NOTES_SQL.trim(), %from_client_id, %to_client_id, "executing SQL");
    let res = sqlx::query(TRANSFER_NOTES_SQL)
        .bind(from_client_id)
        .bind(to_client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Copies non-conflicting `question_note_votes` from `from_client_id` to `to_client_id`.
pub async fn transfer_votes(
    conn: &mut PgConnection,
    from_client_id: &str,
    to_client_id: &str,
) -> Result<(), ClientRepoError> {
    const TRANSFER_VOTES_SQL: &str = r#"
INSERT INTO question_note_votes (note_id, client_id, vote, updated_at)
SELECT note_id, $2, vote, updated_at
FROM question_note_votes
WHERE client_id = $1
ON CONFLICT (note_id, client_id) DO NOTHING
"#;

    tracing::debug!(sql = %TRANSFER_VOTES_SQL.trim(), %from_client_id, %to_client_id, "executing SQL");
    let res = sqlx::query(TRANSFER_VOTES_SQL)
        .bind(from_client_id)
        .bind(to_client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Ensures `client_id` exists in `clients` (inserts if missing).
pub async fn ensure_exists(
    conn: &mut PgConnection,
    client_id: &str,
) -> Result<(), ClientRepoError> {
    const ENSURE_CLIENT_SQL: &str = r#"
INSERT INTO clients (id)
VALUES ($1)
ON CONFLICT (id) DO NOTHING
"#;

    tracing::debug!(sql = %ENSURE_CLIENT_SQL.trim(), %client_id, "executing SQL");
    let res = sqlx::query(ENSURE_CLIENT_SQL)
        .bind(client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Deletes `client_id` from `clients` (cascading progress, answers, flags, and remaining votes).
pub async fn delete(conn: &mut PgConnection, client_id: &str) -> Result<(), ClientRepoError> {
    const DELETE_CLIENT_SQL: &str = r#"
DELETE FROM clients
WHERE id = $1
"#;

    tracing::debug!(sql = %DELETE_CLIENT_SQL.trim(), %client_id, "executing SQL");
    let res = sqlx::query(DELETE_CLIENT_SQL)
        .bind(client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

fn map_unique_conflict(err: sqlx::Error, client_id: &str) -> ClientRepoError {
    if let sqlx::Error::Database(db_err) = &err
        && db_err.code().as_deref() == Some("23505")
    {
        return ClientRepoError::AlreadyExists {
            client_id: client_id.to_string(),
        };
    }
    ClientRepoError::Database(err)
}
