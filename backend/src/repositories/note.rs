use sqlx::{FromRow, PgConnection, PgPool};
use thiserror::Error;

/// Errors returned by `question_notes` and `question_note_votes` repository queries.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum NoteRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Raw database row for a question note.
#[derive(Debug, FromRow)]
pub struct QuestionNoteRow {
    pub id: i64,
    pub question_id: String,
    pub parent_id: Option<i64>,
    pub client_id: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
}

/// SQL-aggregated vote summary for a single note.
#[derive(Debug, Clone, Copy, Default, FromRow)]
pub struct NoteVoteSummaryRow {
    pub note_id: i64,
    pub upvotes: i64,
    pub downvotes: i64,
    pub score: i64,
    pub my_vote: i16,
}

/// Lists all notes for a question from `question_notes`.
pub async fn list_by_question(
    pool: &PgPool,
    question_id: &str,
) -> Result<Vec<QuestionNoteRow>, NoteRepoError> {
    const LIST_QUESTION_NOTES_SQL: &str = r#"
SELECT
    id,
    question_id,
    parent_id,
    client_id,
    content,
    TO_CHAR(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
    TO_CHAR(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS updated_at
FROM question_notes
WHERE question_id = $1
"#;

    tracing::debug!(
        sql = %LIST_QUESTION_NOTES_SQL.trim(),
        %question_id,
        "executing SQL"
    );
    let rows = sqlx::query_as::<_, QuestionNoteRow>(LIST_QUESTION_NOTES_SQL)
        .bind(question_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Aggregates vote counts and `my_vote` per `note_id` for all notes on `question_id`.
pub async fn list_vote_summaries_by_question(
    pool: &PgPool,
    question_id: &str,
    client_id: &str,
) -> Result<Vec<NoteVoteSummaryRow>, NoteRepoError> {
    const LIST_VOTE_SUMMARIES_SQL: &str = r#"
SELECT
    v.note_id,
    COUNT(*) FILTER (WHERE v.vote = 1)::bigint AS upvotes,
    COUNT(*) FILTER (WHERE v.vote = -1)::bigint AS downvotes,
    COALESCE(SUM(v.vote), 0)::bigint AS score,
    COALESCE(MAX(v.vote) FILTER (WHERE v.client_id = $2), 0)::smallint AS my_vote
FROM question_note_votes v
JOIN question_notes n ON n.id = v.note_id
WHERE n.question_id = $1
GROUP BY v.note_id
"#;

    tracing::debug!(
        sql = %LIST_VOTE_SUMMARIES_SQL.trim(),
        %question_id,
        %client_id,
        "executing SQL"
    );
    let rows = sqlx::query_as::<_, NoteVoteSummaryRow>(LIST_VOTE_SUMMARIES_SQL)
        .bind(question_id)
        .bind(client_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Aggregates vote counts and `my_vote` for a single note inside a connection/transaction.
pub async fn find_vote_summary(
    conn: &mut PgConnection,
    note_id: i64,
    client_id: &str,
) -> Result<NoteVoteSummaryRow, NoteRepoError> {
    const FIND_VOTE_SUMMARY_SQL: &str = r#"
SELECT
    $1::bigint AS note_id,
    COUNT(*) FILTER (WHERE vote = 1)::bigint AS upvotes,
    COUNT(*) FILTER (WHERE vote = -1)::bigint AS downvotes,
    COALESCE(SUM(vote), 0)::bigint AS score,
    COALESCE(MAX(vote) FILTER (WHERE client_id = $2), 0)::smallint AS my_vote
FROM question_note_votes
WHERE note_id = $1
"#;

    tracing::debug!(sql = %FIND_VOTE_SUMMARY_SQL.trim(), note_id, %client_id, "executing SQL");
    let row = sqlx::query_as::<_, NoteVoteSummaryRow>(FIND_VOTE_SUMMARY_SQL)
        .bind(note_id)
        .bind(client_id)
        .fetch_one(conn)
        .await?;
    tracing::debug!(score = row.score, my_vote = row.my_vote, "SQL result");
    Ok(row)
}

/// Computes the 1-based depth of `parent_id` within `question_id` using a recursive CTE (returns `None` if not found).
pub async fn find_parent_depth(
    conn: &mut PgConnection,
    question_id: &str,
    parent_id: i64,
    max_depth: u32,
) -> Result<Option<u32>, NoteRepoError> {
    const FIND_PARENT_DEPTH_SQL: &str = r#"
WITH RECURSIVE ancestors AS (
    SELECT id, parent_id, 1 AS depth
    FROM question_notes
    WHERE id = $1 AND question_id = $2
    UNION ALL
    SELECT p.id, p.parent_id, a.depth + 1
    FROM question_notes p
    JOIN ancestors a ON p.id = a.parent_id
    WHERE p.question_id = $2 AND a.depth < $3
)
SELECT MAX(depth)::integer FROM ancestors
"#;

    let depth_limit = i32::try_from(max_depth.saturating_add(1)).unwrap_or(i32::MAX);
    tracing::debug!(
        sql = %FIND_PARENT_DEPTH_SQL.trim(),
        parent_id,
        %question_id,
        depth_limit,
        "executing SQL"
    );
    let depth: Option<i32> = sqlx::query_scalar(FIND_PARENT_DEPTH_SQL)
        .bind(parent_id)
        .bind(question_id)
        .bind(depth_limit)
        .fetch_one(conn)
        .await?;
    let depth_u32 = depth.and_then(|d| u32::try_from(d).ok());
    tracing::debug!(?depth_u32, "SQL result");
    Ok(depth_u32)
}

/// Inserts a new note or nested reply for a question.
pub async fn insert(
    conn: &mut PgConnection,
    question_id: &str,
    parent_id: Option<i64>,
    client_id: &str,
    content: &str,
) -> Result<QuestionNoteRow, NoteRepoError> {
    const INSERT_QUESTION_NOTE_SQL: &str = r#"
INSERT INTO question_notes (question_id, parent_id, client_id, content)
VALUES ($1, $2, $3, $4)
RETURNING
    id,
    question_id,
    parent_id,
    client_id,
    content,
    TO_CHAR(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
    TO_CHAR(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS updated_at
"#;

    tracing::debug!(
        sql = %INSERT_QUESTION_NOTE_SQL.trim(),
        %question_id,
        ?parent_id,
        %client_id,
        "executing SQL"
    );
    let row = sqlx::query_as::<_, QuestionNoteRow>(INSERT_QUESTION_NOTE_SQL)
        .bind(question_id)
        .bind(parent_id)
        .bind(client_id)
        .bind(content)
        .fetch_one(conn)
        .await?;
    tracing::debug!(note_id = row.id, "SQL result");
    Ok(row)
}

/// Fetches the owner `client_id` of a note on `question_id` (returns `None` if note does not exist).
pub async fn find_owner(
    conn: &mut PgConnection,
    note_id: i64,
    question_id: &str,
) -> Result<Option<String>, NoteRepoError> {
    const FIND_NOTE_OWNER_SQL: &str = r#"
SELECT client_id
FROM question_notes
WHERE id = $1 AND question_id = $2
"#;

    tracing::debug!(sql = %FIND_NOTE_OWNER_SQL.trim(), note_id, %question_id, "executing SQL");
    let owner: Option<String> = sqlx::query_scalar(FIND_NOTE_OWNER_SQL)
        .bind(note_id)
        .bind(question_id)
        .fetch_optional(conn)
        .await?;
    tracing::debug!(found = owner.is_some(), "SQL result");
    Ok(owner)
}

/// Updates the content of a note owned by `client_id`.
pub async fn update(
    conn: &mut PgConnection,
    note_id: i64,
    question_id: &str,
    client_id: &str,
    content: &str,
) -> Result<Option<QuestionNoteRow>, NoteRepoError> {
    const UPDATE_QUESTION_NOTE_SQL: &str = r#"
UPDATE question_notes
SET content = $1, updated_at = NOW()
WHERE id = $2 AND question_id = $3 AND client_id = $4
RETURNING
    id,
    question_id,
    parent_id,
    client_id,
    content,
    TO_CHAR(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at,
    TO_CHAR(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS updated_at
"#;

    tracing::debug!(
        sql = %UPDATE_QUESTION_NOTE_SQL.trim(),
        note_id,
        %question_id,
        %client_id,
        "executing SQL"
    );
    let row = sqlx::query_as::<_, QuestionNoteRow>(UPDATE_QUESTION_NOTE_SQL)
        .bind(content)
        .bind(note_id)
        .bind(question_id)
        .bind(client_id)
        .fetch_optional(conn)
        .await?;
    tracing::debug!(updated = row.is_some(), "SQL result");
    Ok(row)
}

/// Deletes a note owned by `client_id` and returns the affected row count.
pub async fn delete(
    conn: &mut PgConnection,
    note_id: i64,
    question_id: &str,
    client_id: &str,
) -> Result<u64, NoteRepoError> {
    const DELETE_QUESTION_NOTE_SQL: &str = r#"
DELETE FROM question_notes
WHERE id = $1 AND question_id = $2 AND client_id = $3
"#;

    tracing::debug!(
        sql = %DELETE_QUESTION_NOTE_SQL.trim(),
        note_id,
        %question_id,
        %client_id,
        "executing SQL"
    );
    let res = sqlx::query(DELETE_QUESTION_NOTE_SQL)
        .bind(note_id)
        .bind(question_id)
        .bind(client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(res.rows_affected())
}

/// Checks whether a note exists on the given question inside a connection/transaction.
pub async fn exists(
    conn: &mut PgConnection,
    note_id: i64,
    question_id: &str,
) -> Result<bool, NoteRepoError> {
    const CHECK_NOTE_EXISTS_SQL: &str = r#"
SELECT EXISTS(
    SELECT 1 FROM question_notes
    WHERE id = $1 AND question_id = $2
)
"#;

    tracing::debug!(
        sql = %CHECK_NOTE_EXISTS_SQL.trim(),
        note_id,
        %question_id,
        "executing SQL"
    );
    let found: bool = sqlx::query_scalar(CHECK_NOTE_EXISTS_SQL)
        .bind(note_id)
        .bind(question_id)
        .fetch_one(conn)
        .await?;
    tracing::debug!(exists = found, "SQL result");
    Ok(found)
}

/// Inserts or updates a client's vote on a question note.
pub async fn upsert_vote(
    conn: &mut PgConnection,
    note_id: i64,
    client_id: &str,
    vote: i16,
) -> Result<(), NoteRepoError> {
    const UPSERT_NOTE_VOTE_SQL: &str = r#"
INSERT INTO question_note_votes (note_id, client_id, vote, updated_at)
VALUES ($1, $2, $3, NOW())
ON CONFLICT (note_id, client_id) DO UPDATE SET
    vote = EXCLUDED.vote,
    updated_at = NOW()
"#;

    tracing::debug!(
        sql = %UPSERT_NOTE_VOTE_SQL.trim(),
        note_id,
        %client_id,
        vote,
        "executing SQL"
    );
    let res = sqlx::query(UPSERT_NOTE_VOTE_SQL)
        .bind(note_id)
        .bind(client_id)
        .bind(vote)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Removes a client's vote on a question note.
pub async fn delete_vote(
    conn: &mut PgConnection,
    note_id: i64,
    client_id: &str,
) -> Result<(), NoteRepoError> {
    const DELETE_NOTE_VOTE_SQL: &str = r#"
DELETE FROM question_note_votes
WHERE note_id = $1 AND client_id = $2
"#;

    tracing::debug!(
        sql = %DELETE_NOTE_VOTE_SQL.trim(),
        note_id,
        %client_id,
        "executing SQL"
    );
    let res = sqlx::query(DELETE_NOTE_VOTE_SQL)
        .bind(note_id)
        .bind(client_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}
