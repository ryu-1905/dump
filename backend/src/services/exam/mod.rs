mod stats;

use std::collections::HashMap;

use sqlx::PgPool;
use thiserror::Error;

use crate::{
    models::exam::{ExamDetail, ExamListQuery, ExamSummary, PaginatedExamsResponse},
    repositories::{
        answer::{self as answer_repo, AnswerRepoError},
        exam::{self as exam_repo, ExamRepoError},
        mock_exam::{self as mock_exam_repo, MockExamRepoError},
        question::{self as question_repo, QuestionRepoError},
    },
};

pub(crate) use stats::{OverviewInputs, assemble_overview};

/// Domain errors for exam catalog and overview queries.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ExamError {
    #[error("page must be >= 1, got {page}")]
    InvalidPage { page: i64 },

    #[error("limit must be between 1 and 100, got {limit}")]
    InvalidLimit { limit: i64 },

    #[error("invalid status filter '{value}'")]
    InvalidStatusFilter { value: String },

    #[error("exam '{exam_id}' not found")]
    NotFound { exam_id: String },

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    AnswerRepo(#[from] AnswerRepoError),

    #[error(transparent)]
    QuestionRepo(#[from] QuestionRepoError),

    #[error(transparent)]
    MockExamRepo(#[from] MockExamRepoError),
}

impl From<ExamRepoError> for ExamError {
    fn from(err: ExamRepoError) -> Self {
        match err {
            ExamRepoError::Database(db_err) => Self::Database(db_err),
        }
    }
}

/// Lists exams with optional search, status filtering, and pagination.
pub async fn list_exams(
    pool: &PgPool,
    client_id: &str,
    query: &ExamListQuery,
) -> Result<PaginatedExamsResponse, ExamError> {
    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(6);

    if page < 1 {
        return Err(ExamError::InvalidPage { page });
    }
    if !(1..=100).contains(&limit) {
        return Err(ExamError::InvalidLimit { limit });
    }

    let search = query.q.as_deref().map(str::trim).filter(|s| !s.is_empty());

    let status = stats::StatusFilter::parse(query.status.as_deref())
        .inspect_err(|err| tracing::warn!(error = %err, "invalid exam status filter"))?;

    tracing::debug!(%client_id, page, limit, ?status, "listing exams");

    let (exams, answer_counts, progress_rows) = tokio::try_join!(
        exam_repo::list_all_exams(pool),
        exam_repo::list_client_answered_counts_by_exam(pool, client_id),
        exam_repo::list_client_progress_with_index(pool, client_id),
    )?;

    let answer_count_map: HashMap<String, i64> = answer_counts
        .into_iter()
        .map(|r| (r.exam_id, r.answered_count))
        .collect();
    let progress_map: HashMap<String, Option<i32>> = progress_rows
        .into_iter()
        .map(|r| (r.exam_id, r.last_question_index))
        .collect();

    let summaries: Vec<ExamSummary> = exams
        .into_iter()
        .map(|exam| ExamSummary {
            answered_count: *answer_count_map.get(&exam.id).unwrap_or(&0),
            last_question_index: progress_map.get(&exam.id).copied().flatten(),
            id: exam.id,
            code: exam.code,
            title: exam.title,
            vendor: exam.vendor,
            total_questions: exam.total_questions,
            updated_at: exam.updated_at,
        })
        .collect();

    Ok(stats::filter_and_paginate_exams(
        summaries, search, status, page, limit,
    ))
}

/// Fetches full exam overview metadata and per-topic/type/case-study/mock-exam progress.
pub async fn get_exam_overview(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
) -> Result<ExamDetail, ExamError> {
    tracing::debug!(%exam_id, %client_id, "fetching exam overview");

    let (
        exam_opt,
        last_question_id,
        topic_rows,
        case_study_rows,
        question_series_rows,
        mock_exam_rows,
        mock_question_rows,
        question_rows,
        answered_ids,
    ) = tokio::try_join!(
        async {
            exam_repo::find_exam(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            exam_repo::find_client_progress(pool, client_id, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            exam_repo::list_topics(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            exam_repo::list_case_studies(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            exam_repo::list_question_series(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            mock_exam_repo::list_mock_exams(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            mock_exam_repo::list_mock_exam_questions(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            question_repo::list_question_meta(pool, exam_id)
                .await
                .map_err(ExamError::from)
        },
        async {
            answer_repo::list_answered_question_ids_by_exam(pool, client_id, exam_id)
                .await
                .map_err(ExamError::from)
        },
    )?;

    let exam = exam_opt.ok_or_else(|| {
        tracing::warn!(%exam_id, "exam not found");
        ExamError::NotFound {
            exam_id: exam_id.to_string(),
        }
    })?;

    Ok(stats::assemble_overview(OverviewInputs {
        exam,
        last_question_id: last_question_id.as_deref(),
        topic_rows,
        case_study_rows,
        question_series_rows,
        mock_exam_rows,
        mock_question_rows: &mock_question_rows,
        question_rows: &question_rows,
        answered_ids: &answered_ids,
    }))
}
