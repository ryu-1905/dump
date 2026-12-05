use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use thiserror::Error;

use crate::models::answer::AnswerValue;

/// Errors returned by `client_answers` repository queries.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AnswerRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Raw row from `client_answers` for a client and exam.
#[derive(Debug, FromRow)]
pub struct ClientAnswerRow {
    pub question_id: String,
    pub submitted_answer: Json<AnswerValue>,
    pub earned_points: i16,
    pub is_correct: bool,
}

/// Lightweight answer row for mock exam report calculation.
#[derive(Debug, FromRow)]
pub struct ReportAnswerRow {
    pub question_id: String,
    pub earned_points: i16,
    pub is_correct: bool,
}

/// Lists `question_id`s answered by `client_id` within `exam_id`.
pub async fn list_answered_question_ids_by_exam(
    pool: &PgPool,
    client_id: &str,
    exam_id: &str,
) -> Result<Vec<String>, AnswerRepoError> {
    const LIST_ANSWERED_BY_EXAM_SQL: &str = r#"
SELECT ca.question_id
FROM client_answers ca
JOIN questions q ON q.id = ca.question_id
WHERE ca.client_id = $1 AND q.exam_id = $2
"#;

    tracing::debug!(
        sql = %LIST_ANSWERED_BY_EXAM_SQL.trim(),
        %client_id,
        %exam_id,
        "executing SQL"
    );
    let ids: Vec<String> = sqlx::query_scalar(LIST_ANSWERED_BY_EXAM_SQL)
        .bind(client_id)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = ids.len(), "SQL result");
    Ok(ids)
}

/// Lists all submitted answers for `(client_id, exam_id)`.
pub async fn list_client_answers_by_exam(
    pool: &PgPool,
    client_id: &str,
    exam_id: &str,
) -> Result<Vec<ClientAnswerRow>, AnswerRepoError> {
    const LIST_CLIENT_ANSWERS_BY_EXAM_SQL: &str = r#"
SELECT ca.question_id, ca.submitted_answer, ca.earned_points, ca.is_correct
FROM client_answers ca
JOIN questions q ON q.id = ca.question_id
WHERE ca.client_id = $1 AND q.exam_id = $2
"#;

    tracing::debug!(
        sql = %LIST_CLIENT_ANSWERS_BY_EXAM_SQL.trim(),
        %client_id,
        %exam_id,
        "executing SQL"
    );
    let rows = sqlx::query_as::<_, ClientAnswerRow>(LIST_CLIENT_ANSWERS_BY_EXAM_SQL)
        .bind(client_id)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Lists client answers for a mock exam's questions (`mock_exam_questions`).
pub async fn list_client_answers_for_mock(
    pool: &PgPool,
    client_id: &str,
    exam_id: &str,
    mock_exam_id: &str,
) -> Result<Vec<ReportAnswerRow>, AnswerRepoError> {
    const LIST_CLIENT_ANSWERS_FOR_MOCK_SQL: &str = r#"
SELECT ca.question_id, ca.earned_points, ca.is_correct
FROM client_answers ca
JOIN mock_exam_questions meq ON meq.question_id = ca.question_id
WHERE ca.client_id = $1 AND meq.exam_id = $2 AND meq.mock_exam_id = $3
"#;

    tracing::debug!(
        sql = %LIST_CLIENT_ANSWERS_FOR_MOCK_SQL.trim(),
        %client_id,
        %exam_id,
        %mock_exam_id,
        "executing SQL"
    );
    let rows = sqlx::query_as::<_, ReportAnswerRow>(LIST_CLIENT_ANSWERS_FOR_MOCK_SQL)
        .bind(client_id)
        .bind(exam_id)
        .bind(mock_exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Inserts or updates a client's graded answer in `client_answers`.
pub async fn upsert_answer(
    conn: &mut PgConnection,
    client_id: &str,
    question_id: &str,
    submitted_answer: &AnswerValue,
    earned_points: i16,
    is_correct: bool,
) -> Result<(), AnswerRepoError> {
    const UPSERT_CLIENT_ANSWER_SQL: &str = r#"
INSERT INTO client_answers (
    client_id, question_id, submitted_answer, earned_points, is_correct, answered_at
)
VALUES ($1, $2, $3, $4, $5, NOW())
ON CONFLICT (client_id, question_id) DO UPDATE SET
    submitted_answer = EXCLUDED.submitted_answer,
    earned_points = EXCLUDED.earned_points,
    is_correct = EXCLUDED.is_correct,
    answered_at = NOW()
"#;

    tracing::debug!(
        sql = %UPSERT_CLIENT_ANSWER_SQL.trim(),
        %client_id,
        %question_id,
        earned_points,
        is_correct,
        "executing SQL"
    );
    let res = sqlx::query(UPSERT_CLIENT_ANSWER_SQL)
        .bind(client_id)
        .bind(question_id)
        .bind(Json(submitted_answer))
        .bind(earned_points)
        .bind(is_correct)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Deletes a client's submitted answer for a single question.
pub async fn delete_question_answer(
    pool: &PgPool,
    client_id: &str,
    question_id: &str,
) -> Result<(), AnswerRepoError> {
    const DELETE_QUESTION_ANSWER_SQL: &str = r#"
DELETE FROM client_answers
WHERE client_id = $1 AND question_id = $2
"#;

    tracing::debug!(
        sql = %DELETE_QUESTION_ANSWER_SQL.trim(),
        %client_id,
        %question_id,
        "executing SQL"
    );
    let res = sqlx::query(DELETE_QUESTION_ANSWER_SQL)
        .bind(client_id)
        .bind(question_id)
        .execute(pool)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Deletes a client's submitted answers for a specific list of `question_ids`.
pub async fn delete_answers_by_question_ids(
    conn: &mut PgConnection,
    client_id: &str,
    question_ids: &[String],
) -> Result<(), AnswerRepoError> {
    const DELETE_ANSWERS_BY_QUESTION_IDS_SQL: &str = r#"
DELETE FROM client_answers
WHERE client_id = $1 AND question_id = ANY($2)
"#;

    tracing::debug!(
        sql = %DELETE_ANSWERS_BY_QUESTION_IDS_SQL.trim(),
        %client_id,
        question_count = question_ids.len(),
        "executing SQL"
    );
    let res = sqlx::query(DELETE_ANSWERS_BY_QUESTION_IDS_SQL)
        .bind(client_id)
        .bind(question_ids)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}
