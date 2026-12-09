mod grading;

use std::collections::HashSet;

use sqlx::PgPool;
use thiserror::Error;

use crate::{
    models::{
        answer::{ResetQuestionResponse, SubmitAnswerRequest},
        common::{PracticeScope, PracticeScopeError},
        exam::{ResetExamQuery, ResetExamResponse},
        question::ExamAnswerRecord,
    },
    repositories::{
        answer::{self, AnswerRepoError},
        client::{self, ClientRepoError},
        exam::{self as exam_repo, ExamRepoError},
        mock_exam::{self as mock_exam_repo, MockExamRepoError},
        question::{self as question_repo, QuestionRepoError},
    },
};

/// Errors returned by answer domain services.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum AnswerError {
    #[error("questionId must not be empty")]
    EmptyQuestionId,

    #[error("exam '{exam_id}' not found")]
    ExamNotFound { exam_id: String },

    #[error("question '{question_id}' not found in exam '{exam_id}'")]
    QuestionNotFound {
        exam_id: String,
        question_id: String,
    },

    #[error(transparent)]
    InvalidScope(#[from] PracticeScopeError),

    #[error("question '{question_id}' is a simulation without gradable input")]
    SimulationNotGradable { question_id: String },

    #[error("question '{question_id}' expects {expected}")]
    InvalidAnswerFormat {
        question_id: String,
        expected: &'static str,
    },

    #[error("invalid option id '{option_id}' for question '{question_id}'")]
    InvalidOptionId {
        question_id: String,
        option_id: String,
    },

    #[error("duplicate option id '{option_id}' for question '{question_id}'")]
    DuplicateOptionId {
        question_id: String,
        option_id: String,
    },

    #[error("duplicate mapping key '{key}' for question '{question_id}'")]
    DuplicateMappingKey { question_id: String, key: String },

    #[error("single-choice question requires exactly 1 selected option, got {actual}")]
    SingleChoiceCountInvalid { actual: usize },

    #[error(
        "multiple-choice question requires exactly {required_count} selected options, got {actual}"
    )]
    MultipleChoiceCountInvalid {
        required_count: usize,
        actual: usize,
    },

    #[error("invalid slot id '{slot_id}' for question '{question_id}'")]
    InvalidSlotId {
        question_id: String,
        slot_id: String,
    },

    #[error("invalid choice id '{choice_id}' for slot '{slot_id}'")]
    InvalidSlotChoiceId { slot_id: String, choice_id: String },

    #[error("all {expected_slots} hotspot slots must be answered, got {actual}")]
    IncompleteHotspot {
        expected_slots: usize,
        actual: usize,
    },

    #[error("invalid target id '{target_id}' for question '{question_id}'")]
    InvalidTargetId {
        question_id: String,
        target_id: String,
    },

    #[error("invalid pool id '{pool_id}' for question '{question_id}'")]
    InvalidPoolId {
        question_id: String,
        pool_id: String,
    },

    #[error("pool item '{pool_id}' cannot be reused for question '{question_id}'")]
    PoolItemNotReusable {
        question_id: String,
        pool_id: String,
    },

    #[error("all {expected_targets} drag-and-drop targets must be filled, got {actual}")]
    IncompleteDragDrop {
        expected_targets: usize,
        actual: usize,
    },

    #[error("question '{question_id}' is missing a valid answer_key")]
    MissingOrInvalidAnswerKey { question_id: String },

    #[error("invalid spec on question '{question_id}': {reason}")]
    InvalidQuestionSpec { question_id: String, reason: String },

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error(transparent)]
    AnswerRepo(#[from] AnswerRepoError),

    #[error(transparent)]
    ClientRepo(#[from] ClientRepoError),

    #[error(transparent)]
    ExamRepo(#[from] ExamRepoError),

    #[error(transparent)]
    QuestionRepo(#[from] QuestionRepoError),

    #[error(transparent)]
    MockExamRepo(#[from] MockExamRepoError),
}

/// Grades and persists a client's answer submission, updating `last_question_id`.
pub async fn submit_answer(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
    payload: &SubmitAnswerRequest,
) -> Result<ExamAnswerRecord, AnswerError> {
    let qid = question_id.trim();
    if qid.is_empty() {
        return Err(AnswerError::EmptyQuestionId);
    }

    let question = question_repo::find_for_grading(pool, exam_id, qid)
        .await?
        .ok_or_else(|| AnswerError::QuestionNotFound {
            exam_id: exam_id.to_string(),
            question_id: qid.to_string(),
        })?;

    let (normalized_answer, earned_points, is_correct) = grading::grade_answer(
        qid,
        question.question_type,
        &question.spec,
        question.answer_key.as_ref().map(|j| &j.0),
        question.max_points,
        &payload.submitted_answer,
    )?;

    let mut tx = pool.begin().await?;
    client::ensure_exists(&mut tx, client_id).await?;
    answer::upsert_answer(
        &mut tx,
        client_id,
        qid,
        &normalized_answer,
        earned_points,
        is_correct,
    )
    .await?;
    exam_repo::upsert_last_question(&mut tx, client_id, exam_id, qid).await?;
    tx.commit().await?;

    Ok(ExamAnswerRecord {
        question_id: qid.to_string(),
        submitted_answer: normalized_answer,
        earned_points,
        max_points: question.max_points,
        is_correct,
    })
}

/// Deletes a client's submitted answer for a single question so it returns to unanswered state.
/// Flags are preserved until the user manually unflags the question.
pub async fn reset_question_answer(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    question_id: &str,
) -> Result<ResetQuestionResponse, AnswerError> {
    let qid = question_id.trim();
    if qid.is_empty() {
        return Err(AnswerError::EmptyQuestionId);
    }
    if question_repo::find_index(pool, exam_id, qid)
        .await?
        .is_none()
    {
        return Err(AnswerError::QuestionNotFound {
            exam_id: exam_id.to_string(),
            question_id: qid.to_string(),
        });
    }

    answer::delete_question_answer(pool, client_id, qid).await?;

    Ok(ResetQuestionResponse {
        question_id: qid.to_string(),
        reset: true,
    })
}

/// Resets submitted answers (either for a specific scope or the entire exam).
/// Review flags (`client_question_flags`) are never deleted on reset.
pub async fn reset_exam_progress(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    query: &ResetExamQuery,
) -> Result<ResetExamResponse, AnswerError> {
    let scope = PracticeScope::parse(query.mode.as_deref(), query.id.as_deref())?;

    let (exam_opt, all_meta, mock_orders_opt) = tokio::try_join!(
        async {
            exam_repo::find_exam(pool, exam_id)
                .await
                .map_err(AnswerError::from)
        },
        async {
            question_repo::list_question_meta(pool, exam_id)
                .await
                .map_err(AnswerError::from)
        },
        async {
            match scope.mock_exam_id() {
                Some(me_id) => mock_exam_repo::list_mock_question_orders(pool, exam_id, me_id)
                    .await
                    .map(Some)
                    .map_err(AnswerError::from),
                None => Ok(None),
            }
        }
    )?;

    if exam_opt.is_none() {
        return Err(AnswerError::ExamNotFound {
            exam_id: exam_id.to_string(),
        });
    }

    let mock_set: Option<HashSet<String>> =
        mock_orders_opt.map(|rows| rows.into_iter().map(|r| r.question_id).collect());

    let question_ids: Vec<String> = all_meta
        .into_iter()
        .filter(|q| {
            scope.matches_meta(
                &q.topic_id,
                q.case_study_id.as_deref(),
                q.series_id.as_deref(),
                q.question_type,
                mock_set
                    .as_ref()
                    .is_some_and(|allowed| allowed.contains(&q.id)),
            )
        })
        .map(|q| q.id)
        .collect();

    let mut tx = pool.begin().await?;
    if !question_ids.is_empty() {
        answer::delete_answers_by_question_ids(&mut tx, client_id, &question_ids).await?;
    }
    if scope.is_all() {
        exam_repo::delete_exam_progress(&mut tx, client_id, exam_id).await?;
    }
    tx.commit().await?;

    Ok(ResetExamResponse {
        exam_id: exam_id.to_string(),
        reset: true,
    })
}
