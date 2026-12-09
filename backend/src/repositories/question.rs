use serde_json::Value;
use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use thiserror::Error;

use crate::models::{
    answer::AnswerValue,
    common::{LocalizedText, QuestionType},
};

/// Errors returned by `questions` and `client_question_flags` repository queries.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum QuestionRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Lightweight metadata row from `questions` (excludes heavy prompt/spec/explanation fields).
#[derive(Debug, FromRow)]
pub struct QuestionMetaRow {
    pub id: String,
    pub topic_id: String,
    pub case_study_id: Option<String>,
    pub series_id: Option<String>,
    pub question_type: QuestionType,
    pub question_index: i32,
}

/// Raw database row for full question details.
#[derive(Debug, FromRow)]
pub struct QuestionDetailRow {
    pub id: String,
    pub topic_id: String,
    pub case_study_id: Option<String>,
    pub series_id: Option<String>,
    pub question_index: i32,
    pub question_type: QuestionType,
    pub prompt: Json<LocalizedText>,
    pub spec: Value,
    pub answer_key: Option<Json<AnswerValue>>,
    pub max_points: i16,
    pub explanation: Json<LocalizedText>,
    pub keywords: Json<LocalizedText<Vec<String>>>,
}

/// Raw database row for grading a submitted question answer.
#[derive(Debug, FromRow)]
pub struct QuestionForGradingRow {
    pub question_type: QuestionType,
    pub spec: Value,
    pub answer_key: Option<Json<AnswerValue>>,
    pub max_points: i16,
}

/// Lists lightweight metadata for all questions in `exam_id` ordered by `question_index ASC`.
pub async fn list_question_meta(
    pool: &PgPool,
    exam_id: &str,
) -> Result<Vec<QuestionMetaRow>, QuestionRepoError> {
    const LIST_QUESTION_META_SQL: &str = r#"
SELECT id, topic_id, case_study_id, series_id, question_type, question_index
FROM questions
WHERE exam_id = $1
ORDER BY question_index ASC
"#;

    tracing::debug!(sql = %LIST_QUESTION_META_SQL.trim(), %exam_id, "executing SQL");
    let rows = sqlx::query_as::<_, QuestionMetaRow>(LIST_QUESTION_META_SQL)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Fetches full details for a single question by ID (returns `None` if absent).
pub async fn find_detail(
    pool: &PgPool,
    question_id: &str,
) -> Result<Option<QuestionDetailRow>, QuestionRepoError> {
    const GET_QUESTION_DETAIL_SQL: &str = r#"
SELECT
    id,
    topic_id,
    case_study_id,
    series_id,
    question_index,
    question_type,
    prompt,
    spec,
    answer_key,
    max_points,
    explanation,
    keywords
FROM questions
WHERE id = $1
"#;

    tracing::debug!(sql = %GET_QUESTION_DETAIL_SQL.trim(), %question_id, "executing SQL");
    let row = sqlx::query_as::<_, QuestionDetailRow>(GET_QUESTION_DETAIL_SQL)
        .bind(question_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}

/// Fetches `question_index` for a question within an exam.
pub async fn find_index(
    pool: &PgPool,
    exam_id: &str,
    question_id: &str,
) -> Result<Option<i32>, QuestionRepoError> {
    const GET_QUESTION_INDEX_SQL: &str = r#"
SELECT question_index
FROM questions
WHERE exam_id = $1 AND id = $2
"#;

    tracing::debug!(
        sql = %GET_QUESTION_INDEX_SQL.trim(),
        %exam_id,
        %question_id,
        "executing SQL"
    );
    let index: Option<i32> = sqlx::query_scalar(GET_QUESTION_INDEX_SQL)
        .bind(exam_id)
        .bind(question_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(?index, "SQL result");
    Ok(index)
}

/// Fetches question grading metadata (`spec`, `answer_key`, `max_points`).
pub async fn find_for_grading(
    pool: &PgPool,
    exam_id: &str,
    question_id: &str,
) -> Result<Option<QuestionForGradingRow>, QuestionRepoError> {
    const GET_QUESTION_FOR_GRADING_SQL: &str = r#"
SELECT
    question_type,
    spec,
    answer_key,
    max_points
FROM questions
WHERE exam_id = $1 AND id = $2
"#;

    tracing::debug!(
        sql = %GET_QUESTION_FOR_GRADING_SQL.trim(),
        %exam_id,
        %question_id,
        "executing SQL"
    );
    let row = sqlx::query_as::<_, QuestionForGradingRow>(GET_QUESTION_FOR_GRADING_SQL)
        .bind(exam_id)
        .bind(question_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}

/// Lists all `question_id`s flagged by `client_id` within `exam_id`.
pub async fn list_flagged_question_ids_by_exam(
    pool: &PgPool,
    client_id: &str,
    exam_id: &str,
) -> Result<Vec<String>, QuestionRepoError> {
    const LIST_FLAGGED_BY_EXAM_SQL: &str = r#"
SELECT f.question_id
FROM client_question_flags f
JOIN questions q ON q.id = f.question_id
WHERE f.client_id = $1 AND q.exam_id = $2
"#;

    tracing::debug!(
        sql = %LIST_FLAGGED_BY_EXAM_SQL.trim(),
        %client_id,
        %exam_id,
        "executing SQL"
    );
    let ids: Vec<String> = sqlx::query_scalar(LIST_FLAGGED_BY_EXAM_SQL)
        .bind(client_id)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = ids.len(), "SQL result");
    Ok(ids)
}

/// Inserts a review flag for `(client_id, question_id)` if not already flagged.
pub async fn upsert_flag(
    conn: &mut PgConnection,
    client_id: &str,
    question_id: &str,
) -> Result<(), QuestionRepoError> {
    const UPSERT_QUESTION_FLAG_SQL: &str = r#"
INSERT INTO client_question_flags (client_id, question_id, flagged_at)
VALUES ($1, $2, NOW())
ON CONFLICT (client_id, question_id) DO NOTHING
"#;

    tracing::debug!(
        sql = %UPSERT_QUESTION_FLAG_SQL.trim(),
        %client_id,
        %question_id,
        "executing SQL"
    );
    let res = sqlx::query(UPSERT_QUESTION_FLAG_SQL)
        .bind(client_id)
        .bind(question_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Deletes a review flag for `(client_id, question_id)`.
pub async fn delete_flag(
    pool: &PgPool,
    client_id: &str,
    question_id: &str,
) -> Result<(), QuestionRepoError> {
    const DELETE_QUESTION_FLAG_SQL: &str = r#"
DELETE FROM client_question_flags
WHERE client_id = $1 AND question_id = $2
"#;

    tracing::debug!(
        sql = %DELETE_QUESTION_FLAG_SQL.trim(),
        %client_id,
        %question_id,
        "executing SQL"
    );
    let res = sqlx::query(DELETE_QUESTION_FLAG_SQL)
        .bind(client_id)
        .bind(question_id)
        .execute(pool)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}
