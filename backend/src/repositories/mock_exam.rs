use sqlx::{FromRow, PgPool, types::Json};
use thiserror::Error;

use crate::models::common::{LocalizedText, QuestionType};

/// Errors returned by `mock_exams` and `mock_exam_questions` repository queries.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MockExamRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Raw row from `mock_exams`.
#[derive(Debug, FromRow)]
pub struct MockExamRow {
    pub id: String,
    pub title: Json<LocalizedText>,
    pub duration_minutes: i16,
    pub passing_score: i16,
}

/// Raw `(mock_exam_id, question_id)` row from `mock_exam_questions`.
#[derive(Debug, FromRow)]
pub struct MockExamQuestionRow {
    pub mock_exam_id: String,
    pub question_id: String,
}

/// Raw `(question_id, sort_order)` row from `mock_exam_questions`.
#[derive(Debug, FromRow)]
pub struct MockQuestionOrderRow {
    pub question_id: String,
    pub sort_order: i32,
}

/// Question scoring metadata joined with `mock_exam_questions` for report calculation.
#[derive(Debug, FromRow)]
pub struct ReportQuestionRow {
    pub id: String,
    pub question_index: i32,
    pub question_type: QuestionType,
    pub max_points: i16,
    pub topic_id: String,
}

/// Lists all mock exams for `exam_id` ordered by `sort_order ASC, id ASC`.
pub async fn list_mock_exams(
    pool: &PgPool,
    exam_id: &str,
) -> Result<Vec<MockExamRow>, MockExamRepoError> {
    const LIST_MOCK_EXAMS_SQL: &str = r#"
SELECT id, title, duration_minutes, passing_score
FROM mock_exams
WHERE exam_id = $1
ORDER BY sort_order ASC, id ASC
"#;

    tracing::debug!(sql = %LIST_MOCK_EXAMS_SQL.trim(), %exam_id, "executing SQL");
    let rows = sqlx::query_as::<_, MockExamRow>(LIST_MOCK_EXAMS_SQL)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Lists all `(mock_exam_id, question_id)` mappings for `exam_id` with deterministic order.
pub async fn list_mock_exam_questions(
    pool: &PgPool,
    exam_id: &str,
) -> Result<Vec<MockExamQuestionRow>, MockExamRepoError> {
    const LIST_MOCK_EXAM_QUESTIONS_SQL: &str = r#"
SELECT meq.mock_exam_id, meq.question_id
FROM mock_exam_questions meq
JOIN questions q ON q.id = meq.question_id
WHERE meq.exam_id = $1
ORDER BY meq.sort_order ASC, q.question_index ASC
"#;

    tracing::debug!(sql = %LIST_MOCK_EXAM_QUESTIONS_SQL.trim(), %exam_id, "executing SQL");
    let rows = sqlx::query_as::<_, MockExamQuestionRow>(LIST_MOCK_EXAM_QUESTIONS_SQL)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Fetches a single mock exam header by `(exam_id, mock_exam_id)`.
pub async fn find_mock_exam(
    pool: &PgPool,
    exam_id: &str,
    mock_exam_id: &str,
) -> Result<Option<MockExamRow>, MockExamRepoError> {
    const FIND_MOCK_EXAM_SQL: &str = r#"
SELECT id, title, duration_minutes, passing_score
FROM mock_exams
WHERE exam_id = $1 AND id = $2
"#;

    tracing::debug!(
        sql = %FIND_MOCK_EXAM_SQL.trim(),
        %exam_id,
        %mock_exam_id,
        "executing SQL"
    );
    let row = sqlx::query_as::<_, MockExamRow>(FIND_MOCK_EXAM_SQL)
        .bind(exam_id)
        .bind(mock_exam_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}

/// Lists `(question_id, sort_order)` for a mock exam ordered by `sort_order ASC`.
pub async fn list_mock_question_orders(
    pool: &PgPool,
    exam_id: &str,
    mock_exam_id: &str,
) -> Result<Vec<MockQuestionOrderRow>, MockExamRepoError> {
    const LIST_MOCK_QUESTION_ORDERS_SQL: &str = r#"
SELECT question_id, sort_order
FROM mock_exam_questions
WHERE exam_id = $1 AND mock_exam_id = $2
ORDER BY sort_order ASC
"#;

    tracing::debug!(
        sql = %LIST_MOCK_QUESTION_ORDERS_SQL.trim(),
        %exam_id,
        %mock_exam_id,
        "executing SQL"
    );
    let rows = sqlx::query_as::<_, MockQuestionOrderRow>(LIST_MOCK_QUESTION_ORDERS_SQL)
        .bind(exam_id)
        .bind(mock_exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Lists only the questions belonging to `(exam_id, mock_exam_id)` ordered by `sort_order ASC, question_index ASC`.
pub async fn list_mock_questions_for_report(
    pool: &PgPool,
    exam_id: &str,
    mock_exam_id: &str,
) -> Result<Vec<ReportQuestionRow>, MockExamRepoError> {
    const LIST_MOCK_QUESTIONS_FOR_REPORT_SQL: &str = r#"
SELECT q.id, q.question_index, q.question_type, q.max_points, q.topic_id
FROM mock_exam_questions meq
JOIN questions q ON q.id = meq.question_id
WHERE meq.exam_id = $1 AND meq.mock_exam_id = $2
ORDER BY meq.sort_order ASC, q.question_index ASC
"#;

    tracing::debug!(
        sql = %LIST_MOCK_QUESTIONS_FOR_REPORT_SQL.trim(),
        %exam_id,
        %mock_exam_id,
        "executing SQL"
    );
    let rows = sqlx::query_as::<_, ReportQuestionRow>(LIST_MOCK_QUESTIONS_FOR_REPORT_SQL)
        .bind(exam_id)
        .bind(mock_exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}
