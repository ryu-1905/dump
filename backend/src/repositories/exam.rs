use sqlx::{FromRow, PgConnection, PgPool, types::Json};
use thiserror::Error;

use crate::models::{common::LocalizedText, question::CaseStudySection};

/// Repository-level errors for exam, topic, case study, and progress queries.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ExamRepoError {
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

/// Lightweight exam summary row with SQL-aggregated gradable question count.
#[derive(Debug, FromRow)]
pub struct ExamSummaryRow {
    pub id: String,
    pub code: String,
    pub title: String,
    pub vendor: String,
    pub updated_at: String,
    pub total_questions: i64,
}

/// Full exam row from `exams` (includes `description` JSONB).
#[derive(Debug, FromRow)]
pub struct ExamRow {
    pub id: String,
    pub code: String,
    pub title: String,
    pub vendor: String,
    pub updated_at: String,
    pub description: Json<LocalizedText>,
}

/// Client answered count grouped by `exam_id` (excluding `simulation`).
#[derive(Debug, FromRow)]
pub struct ClientExamAnswerCountRow {
    pub exam_id: String,
    pub answered_count: i64,
}

/// Client progress row joined with `questions.question_index`.
#[derive(Debug, FromRow)]
pub struct ClientProgressIndexRow {
    pub exam_id: String,
    pub last_question_index: Option<i32>,
}

/// Raw row from `topics`.
#[derive(Debug, FromRow)]
pub struct TopicRow {
    pub id: String,
    pub name: Json<LocalizedText>,
    pub sort_order: i32,
}

/// Summary row from `case_studies` (excludes heavy `sections` JSONB).
#[derive(Debug, FromRow)]
pub struct CaseStudySummaryRow {
    pub id: String,
    pub title: Json<LocalizedText>,
}

/// Summary row from `question_series`.
#[derive(Debug, FromRow)]
pub struct QuestionSeriesSummaryRow {
    pub id: String,
    pub title: Json<LocalizedText>,
}

/// Full row from `question_series` including `scenario`.
#[derive(Debug, FromRow)]
pub struct QuestionSeriesDetailRow {
    pub id: String,
    pub title: Json<LocalizedText>,
    pub scenario: Option<Json<LocalizedText>>,
}

/// Full row from `case_studies` including `sections`.
#[derive(Debug, FromRow)]
pub struct CaseStudyDetailRow {
    pub id: String,
    pub title: Json<LocalizedText>,
    pub sections: Json<Vec<CaseStudySection>>,
}

/// Lists all exams ordered by `exams.updated_at DESC, id ASC` with gradable question counts.
pub async fn list_all_exams(pool: &PgPool) -> Result<Vec<ExamSummaryRow>, ExamRepoError> {
    const LIST_ALL_EXAMS_SQL: &str = r#"
SELECT
    e.id,
    e.code,
    e.title,
    e.vendor,
    TO_CHAR(e.updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD') AS updated_at,
    COALESCE(q.total_questions, 0)::bigint AS total_questions
FROM exams e
LEFT JOIN (
    SELECT exam_id, COUNT(*)::bigint AS total_questions
    FROM questions
    WHERE question_type <> 'simulation'
    GROUP BY exam_id
) q ON q.exam_id = e.id
ORDER BY e.updated_at DESC, e.id ASC
"#;

    tracing::debug!(sql = %LIST_ALL_EXAMS_SQL.trim(), "executing SQL");
    let rows = sqlx::query_as::<_, ExamSummaryRow>(LIST_ALL_EXAMS_SQL)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Counts answered gradable questions per exam for `client_id`.
pub async fn list_client_answered_counts_by_exam(
    pool: &PgPool,
    client_id: &str,
) -> Result<Vec<ClientExamAnswerCountRow>, ExamRepoError> {
    const LIST_CLIENT_ANSWERED_COUNTS_SQL: &str = r#"
SELECT
    q.exam_id,
    COUNT(*)::bigint AS answered_count
FROM client_answers ca
JOIN questions q ON q.id = ca.question_id
WHERE ca.client_id = $1 AND q.question_type <> 'simulation'
GROUP BY q.exam_id
"#;

    tracing::debug!(sql = %LIST_CLIENT_ANSWERED_COUNTS_SQL.trim(), %client_id, "executing SQL");
    let rows = sqlx::query_as::<_, ClientExamAnswerCountRow>(LIST_CLIENT_ANSWERED_COUNTS_SQL)
        .bind(client_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Lists `last_question_index` per `exam_id` for `client_id`.
pub async fn list_client_progress_with_index(
    pool: &PgPool,
    client_id: &str,
) -> Result<Vec<ClientProgressIndexRow>, ExamRepoError> {
    const LIST_CLIENT_PROGRESS_WITH_INDEX_SQL: &str = r#"
SELECT
    p.exam_id,
    q.question_index AS last_question_index
FROM client_exam_progress p
LEFT JOIN questions q ON q.exam_id = p.exam_id AND q.id = p.last_question_id
WHERE p.client_id = $1
"#;

    tracing::debug!(sql = %LIST_CLIENT_PROGRESS_WITH_INDEX_SQL.trim(), %client_id, "executing SQL");
    let rows = sqlx::query_as::<_, ClientProgressIndexRow>(LIST_CLIENT_PROGRESS_WITH_INDEX_SQL)
        .bind(client_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Fetches a single exam row by ID.
pub async fn find_exam(pool: &PgPool, exam_id: &str) -> Result<Option<ExamRow>, ExamRepoError> {
    const FIND_EXAM_SQL: &str = r#"
SELECT
    id,
    code,
    title,
    vendor,
    TO_CHAR(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD') AS updated_at,
    description
FROM exams
WHERE id = $1
"#;

    tracing::debug!(sql = %FIND_EXAM_SQL.trim(), %exam_id, "executing SQL");
    let row = sqlx::query_as::<_, ExamRow>(FIND_EXAM_SQL)
        .bind(exam_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}

/// Fetches `last_question_id` for `(client_id, exam_id)`.
pub async fn find_client_progress(
    pool: &PgPool,
    client_id: &str,
    exam_id: &str,
) -> Result<Option<String>, ExamRepoError> {
    const FIND_CLIENT_PROGRESS_SQL: &str = r#"
SELECT last_question_id
FROM client_exam_progress
WHERE client_id = $1 AND exam_id = $2
"#;

    tracing::debug!(sql = %FIND_CLIENT_PROGRESS_SQL.trim(), %client_id, %exam_id, "executing SQL");
    let row: Option<Option<String>> = sqlx::query_scalar(FIND_CLIENT_PROGRESS_SQL)
        .bind(client_id)
        .bind(exam_id)
        .fetch_optional(pool)
        .await?;
    let last_question_id = row.flatten();
    tracing::debug!(?last_question_id, "SQL result");
    Ok(last_question_id)
}

/// Upserts `last_question_id` in `client_exam_progress` for `(client_id, exam_id)`.
pub async fn upsert_last_question(
    conn: &mut PgConnection,
    client_id: &str,
    exam_id: &str,
    question_id: &str,
) -> Result<(), ExamRepoError> {
    const UPSERT_LAST_QUESTION_SQL: &str = r#"
INSERT INTO client_exam_progress (client_id, exam_id, last_question_id, updated_at)
VALUES ($1, $2, $3, NOW())
ON CONFLICT (client_id, exam_id) DO UPDATE SET
    last_question_id = EXCLUDED.last_question_id,
    updated_at = NOW()
"#;

    tracing::debug!(
        sql = %UPSERT_LAST_QUESTION_SQL.trim(),
        %client_id,
        %exam_id,
        %question_id,
        "executing SQL"
    );
    let res = sqlx::query(UPSERT_LAST_QUESTION_SQL)
        .bind(client_id)
        .bind(exam_id)
        .bind(question_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Deletes `client_exam_progress` for `(client_id, exam_id)`.
pub async fn delete_exam_progress(
    conn: &mut PgConnection,
    client_id: &str,
    exam_id: &str,
) -> Result<(), ExamRepoError> {
    const DELETE_EXAM_PROGRESS_SQL: &str = r#"
DELETE FROM client_exam_progress
WHERE client_id = $1 AND exam_id = $2
"#;

    tracing::debug!(sql = %DELETE_EXAM_PROGRESS_SQL.trim(), %client_id, %exam_id, "executing SQL");
    let res = sqlx::query(DELETE_EXAM_PROGRESS_SQL)
        .bind(client_id)
        .bind(exam_id)
        .execute(conn)
        .await?;
    tracing::debug!(rows_affected = res.rows_affected(), "SQL result");
    Ok(())
}

/// Lists all topics for `exam_id` ordered by `sort_order ASC, id ASC`.
pub async fn list_topics(pool: &PgPool, exam_id: &str) -> Result<Vec<TopicRow>, ExamRepoError> {
    const LIST_TOPICS_SQL: &str = r#"
SELECT id, name, sort_order
FROM topics
WHERE exam_id = $1
ORDER BY sort_order ASC, id ASC
"#;

    tracing::debug!(sql = %LIST_TOPICS_SQL.trim(), %exam_id, "executing SQL");
    let rows = sqlx::query_as::<_, TopicRow>(LIST_TOPICS_SQL)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Lists all case studies for `exam_id` (summary metadata only).
pub async fn list_case_studies(
    pool: &PgPool,
    exam_id: &str,
) -> Result<Vec<CaseStudySummaryRow>, ExamRepoError> {
    const LIST_CASE_STUDIES_SQL: &str = r#"
SELECT id, title
FROM case_studies
WHERE exam_id = $1
"#;

    tracing::debug!(sql = %LIST_CASE_STUDIES_SQL.trim(), %exam_id, "executing SQL");
    let rows = sqlx::query_as::<_, CaseStudySummaryRow>(LIST_CASE_STUDIES_SQL)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Fetches a full case study (including `sections`) by `(exam_id, case_study_id)`.
pub async fn find_case_study(
    pool: &PgPool,
    exam_id: &str,
    case_study_id: &str,
) -> Result<Option<CaseStudyDetailRow>, ExamRepoError> {
    const FIND_CASE_STUDY_SQL: &str = r#"
SELECT id, title, sections
FROM case_studies
WHERE exam_id = $1 AND id = $2
"#;

    tracing::debug!(
        sql = %FIND_CASE_STUDY_SQL.trim(),
        %exam_id,
        %case_study_id,
        "executing SQL"
    );
    let row = sqlx::query_as::<_, CaseStudyDetailRow>(FIND_CASE_STUDY_SQL)
        .bind(exam_id)
        .bind(case_study_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}

/// Lists all question series for `exam_id` ordered by `sort_order ASC, id ASC`.
pub async fn list_question_series(
    pool: &PgPool,
    exam_id: &str,
) -> Result<Vec<QuestionSeriesSummaryRow>, ExamRepoError> {
    const LIST_QUESTION_SERIES_SQL: &str = r#"
SELECT id, title
FROM question_series
WHERE exam_id = $1
ORDER BY sort_order ASC, id ASC
"#;

    tracing::debug!(sql = %LIST_QUESTION_SERIES_SQL.trim(), %exam_id, "executing SQL");
    let rows = sqlx::query_as::<_, QuestionSeriesSummaryRow>(LIST_QUESTION_SERIES_SQL)
        .bind(exam_id)
        .fetch_all(pool)
        .await?;
    tracing::debug!(count = rows.len(), "SQL result");
    Ok(rows)
}

/// Fetches a full question series (including `scenario`) by `(exam_id, series_id)`.
pub async fn find_question_series(
    pool: &PgPool,
    exam_id: &str,
    series_id: &str,
) -> Result<Option<QuestionSeriesDetailRow>, ExamRepoError> {
    const FIND_QUESTION_SERIES_SQL: &str = r#"
SELECT id, title, scenario
FROM question_series
WHERE exam_id = $1 AND id = $2
"#;

    tracing::debug!(
        sql = %FIND_QUESTION_SERIES_SQL.trim(),
        %exam_id,
        %series_id,
        "executing SQL"
    );
    let row = sqlx::query_as::<_, QuestionSeriesDetailRow>(FIND_QUESTION_SERIES_SQL)
        .bind(exam_id)
        .bind(series_id)
        .fetch_optional(pool)
        .await?;
    tracing::debug!(found = row.is_some(), "SQL result");
    Ok(row)
}
