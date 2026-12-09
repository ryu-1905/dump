mod selector;

use std::collections::{HashMap, HashSet};

use sqlx::PgPool;
use thiserror::Error;

use crate::{
    models::{
        common::{PracticeScope, PracticeScopeError, QuestionFilter, QuestionFilterError},
        question::{
            CaseStudy, ExamAnswerRecord, ExamQuestion, ExamQuestionPayload, ExamQuestionQuery,
            FlagQuestionResponse, QuestionSeries,
        },
    },
    repositories::{
        answer::{self as answer_repo, AnswerRepoError, ClientAnswerRow},
        client::{self, ClientRepoError},
        exam::{self as exam_repo, ExamRepoError},
        mock_exam::{self as mock_exam_repo, MockExamRepoError, MockQuestionOrderRow},
        question::{self as question_repo, QuestionRepoError},
    },
    services::exam::{self as exam_service, ExamError},
};

/// Errors returned by question practice and flagging services.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum QuestionError {
    #[error("query parameter 'q' must be >= 1, got {q}")]
    InvalidQueryIndex { q: i32 },

    #[error(transparent)]
    InvalidFilter(#[from] QuestionFilterError),

    #[error(transparent)]
    InvalidScope(#[from] PracticeScopeError),

    #[error("no matching questions found for this exam/filter")]
    NoMatchingQuestions,

    #[error("questionId must not be empty")]
    EmptyQuestionId,

    #[error("question '{question_id}' not found in exam '{exam_id}'")]
    QuestionNotFound {
        exam_id: String,
        question_id: String,
    },

    #[error(transparent)]
    Exam(#[from] ExamError),

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    AnswerRepo(#[from] AnswerRepoError),

    #[error(transparent)]
    QuestionRepo(#[from] QuestionRepoError),

    #[error(transparent)]
    ClientRepo(#[from] ClientRepoError),

    #[error(transparent)]
    ExamRepo(#[from] ExamRepoError),

    #[error(transparent)]
    MockExamRepo(#[from] MockExamRepoError),
}

async fn ensure_question_exists(
    pool: &PgPool,
    exam_id: &str,
    question_id: &str,
) -> Result<String, QuestionError> {
    let qid = question_id.trim();
    if qid.is_empty() {
        return Err(QuestionError::EmptyQuestionId);
    }
    if question_repo::find_index(pool, exam_id, qid)
        .await?
        .is_none()
    {
        return Err(QuestionError::QuestionNotFound {
            exam_id: exam_id.to_string(),
            question_id: qid.to_string(),
        });
    }
    Ok(qid.to_string())
}

/// Loads the active practice question, navigator items, overview context, and client progress in 2 DB roundtrips.
pub async fn get_question(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    query: &ExamQuestionQuery,
) -> Result<ExamQuestionPayload, QuestionError> {
    if let Some(q) = query.q
        && q < 1
    {
        return Err(QuestionError::InvalidQueryIndex { q });
    }

    let filter = QuestionFilter::parse(query.filter.as_deref())?;
    let scope = PracticeScope::parse(query.mode.as_deref(), query.id.as_deref())?;

    // Roundtrip 1: fetch all exam, scope, answer, and flag metadata concurrently.
    let (
        exam_opt,
        last_question_id,
        topic_rows,
        case_study_rows,
        question_series_rows,
        mock_exam_rows,
        mock_question_rows,
        all_meta,
        client_answers,
        flagged_ids,
        mock_orders_opt,
    ) = tokio::try_join!(
        async {
            exam_repo::find_exam(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            exam_repo::find_client_progress(pool, client_id, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            exam_repo::list_topics(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            exam_repo::list_case_studies(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            exam_repo::list_question_series(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            mock_exam_repo::list_mock_exams(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            mock_exam_repo::list_mock_exam_questions(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            question_repo::list_question_meta(pool, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            answer_repo::list_client_answers_by_exam(pool, client_id, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            question_repo::list_flagged_question_ids_by_exam(pool, client_id, exam_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            match scope.mock_exam_id() {
                Some(me_id) => mock_exam_repo::list_mock_question_orders(pool, exam_id, me_id)
                    .await
                    .map(Some)
                    .map_err(QuestionError::from),
                None => Ok(None::<Vec<MockQuestionOrderRow>>),
            }
        },
    )?;

    let exam_row = exam_opt.ok_or_else(|| ExamError::NotFound {
        exam_id: exam_id.to_string(),
    })?;

    let answer_by_qid: HashMap<&str, &ClientAnswerRow> = client_answers
        .iter()
        .map(|a| (a.question_id.as_str(), a))
        .collect();
    let flagged_set: HashSet<&str> = flagged_ids.iter().map(String::as_str).collect();

    let scoped = selector::filter_and_sort_scoped_questions(
        &all_meta,
        &scope,
        filter,
        mock_orders_opt.as_deref(),
        &answer_by_qid,
        &flagged_set,
    );

    if scoped.is_empty() {
        return Err(QuestionError::NoMatchingQuestions);
    }

    let current_last_index = last_question_id
        .as_deref()
        .and_then(|qid| all_meta.iter().find(|q| q.id == qid))
        .map(|q| q.question_index);
    let selected_pos =
        selector::select_question_position(&scoped, query.q, &scope, filter, current_last_index);
    let selected = scoped[selected_pos];
    let selected_idx = selected.question_index;
    let selected_id = selected.id.clone();
    let selected_case_study_id = selected.case_study_id.clone();
    let selected_series_id = selected.series_id.clone();

    let should_update_progress = scope.is_all() && filter == QuestionFilter::All;
    let effective_last_qid = if should_update_progress {
        Some(selected_id.as_str())
    } else {
        last_question_id.as_deref()
    };

    let answered_ids: Vec<String> = client_answers
        .iter()
        .map(|a| a.question_id.clone())
        .collect();
    let exam = exam_service::assemble_overview(exam_service::OverviewInputs {
        exam: exam_row,
        last_question_id: effective_last_qid,
        topic_rows,
        case_study_rows,
        question_series_rows,
        mock_exam_rows,
        mock_question_rows: &mock_question_rows,
        question_rows: &all_meta,
        answered_ids: &answered_ids,
    });

    let nav_items = selector::build_nav_items(&scoped, &answer_by_qid, &flagged_set);
    let total_in_scope = nav_items.len() as i64;
    let answered_count = exam.summary.answered_count;
    let flagged_count = flagged_set.len() as i64;

    // Roundtrip 2: fetch full question detail, optional case study / series, and optional progress upsert concurrently.
    let (detail_opt, case_study_opt, question_series_opt, ()) = tokio::try_join!(
        async {
            question_repo::find_detail(pool, &selected_id)
                .await
                .map_err(QuestionError::from)
        },
        async {
            match selected_case_study_id.as_deref() {
                Some(cs_id) => exam_repo::find_case_study(pool, exam_id, cs_id)
                    .await
                    .map_err(QuestionError::from),
                None => Ok(None),
            }
        },
        async {
            match selected_series_id.as_deref() {
                Some(s_id) => exam_repo::find_question_series(pool, exam_id, s_id)
                    .await
                    .map_err(QuestionError::from),
                None => Ok(None),
            }
        },
        async {
            if should_update_progress {
                let mut tx = pool.begin().await?;
                client::ensure_exists(&mut tx, client_id).await?;
                exam_repo::upsert_last_question(&mut tx, client_id, exam_id, &selected_id).await?;
                tx.commit().await?;
            }
            Ok::<(), QuestionError>(())
        }
    )?;

    let detail = detail_opt.ok_or_else(|| QuestionError::QuestionNotFound {
        exam_id: exam_id.to_string(),
        question_id: selected_id.clone(),
    })?;

    let case_study = case_study_opt.map(|cs| CaseStudy {
        id: cs.id,
        title: cs.title.0,
        sections: cs.sections.0,
    });

    let question_series = question_series_opt.map(|s| QuestionSeries {
        id: s.id,
        title: s.title.0,
        scenario: s.scenario.map(|j| j.0),
    });

    let answer = answer_by_qid
        .get(detail.id.as_str())
        .map(|row| ExamAnswerRecord {
            question_id: row.question_id.clone(),
            submitted_answer: row.submitted_answer.0.clone(),
            earned_points: row.earned_points,
            max_points: detail.max_points,
            is_correct: row.is_correct,
        });

    let is_flagged = flagged_set.contains(detail.id.as_str());

    let question = ExamQuestion {
        id: detail.id,
        topic_id: detail.topic_id,
        case_study_id: detail.case_study_id,
        series_id: detail.series_id,
        index: detail.question_index,
        question_type: detail.question_type,
        prompt: detail.prompt.0,
        spec: detail.spec,
        answer_key: detail.answer_key.map(|j| j.0),
        max_points: detail.max_points,
        explanation: detail.explanation.0,
        keywords: detail.keywords.0,
    };

    Ok(ExamQuestionPayload {
        exam,
        total_in_scope,
        current_index: selected_idx,
        question,
        case_study,
        question_series,
        answer,
        is_flagged,
        nav_items,
        answered_count,
        flagged_count,
    })
}

/// Marks a question as flagged for review by `client_id`.
pub async fn flag_question(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
) -> Result<FlagQuestionResponse, QuestionError> {
    let qid = ensure_question_exists(pool, exam_id, question_id).await?;

    let mut tx = pool.begin().await?;
    client::ensure_exists(&mut tx, client_id).await?;
    question_repo::upsert_flag(&mut tx, client_id, &qid).await?;
    tx.commit().await?;

    Ok(FlagQuestionResponse {
        question_id: qid,
        is_flagged: true,
    })
}

/// Removes a review flag for `client_id` on `question_id`.
pub async fn unflag_question(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
) -> Result<FlagQuestionResponse, QuestionError> {
    let qid = ensure_question_exists(pool, exam_id, question_id).await?;

    question_repo::delete_flag(pool, client_id, &qid).await?;

    Ok(FlagQuestionResponse {
        question_id: qid,
        is_flagged: false,
    })
}
