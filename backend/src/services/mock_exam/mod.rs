mod report;

use std::collections::{HashMap, HashSet};

use sqlx::PgPool;
use thiserror::Error;

use crate::{
    models::mock_exam::MockExamReport,
    repositories::{
        answer::{self as answer_repo, AnswerRepoError, ReportAnswerRow},
        exam::{self as exam_repo, ExamRepoError, TopicRow},
        mock_exam::{self as mock_exam_repo, MockExamRepoError},
        question::{self as question_repo, QuestionRepoError},
    },
};

/// Errors returned by mock exam report services.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum MockExamError {
    #[error("mock exam '{mock_exam_id}' not found in exam '{exam_id}'")]
    NotFound {
        exam_id: String,
        mock_exam_id: String,
    },

    #[error(transparent)]
    Repository(#[from] MockExamRepoError),

    #[error(transparent)]
    ExamRepo(#[from] ExamRepoError),

    #[error(transparent)]
    AnswerRepo(#[from] AnswerRepoError),

    #[error(transparent)]
    QuestionRepo(#[from] QuestionRepoError),
}

/// Computes a client's score report for `(exam_id, mock_exam_id)`.
pub async fn get_report(
    pool: &PgPool,
    exam_id: &str,
    client_id: &str,
    mock_exam_id: &str,
) -> Result<MockExamReport, MockExamError> {
    tracing::debug!(%exam_id, %client_id, %mock_exam_id, "fetching mock exam report");

    let (exam_opt, mock_opt, topic_rows, mock_questions, answer_rows, flagged_ids) = tokio::try_join!(
        async {
            exam_repo::find_exam(pool, exam_id)
                .await
                .map_err(MockExamError::from)
        },
        async {
            mock_exam_repo::find_mock_exam(pool, exam_id, mock_exam_id)
                .await
                .map_err(MockExamError::from)
        },
        async {
            exam_repo::list_topics(pool, exam_id)
                .await
                .map_err(MockExamError::from)
        },
        async {
            mock_exam_repo::list_mock_questions_for_report(pool, exam_id, mock_exam_id)
                .await
                .map_err(MockExamError::from)
        },
        async {
            answer_repo::list_client_answers_for_mock(pool, client_id, exam_id, mock_exam_id)
                .await
                .map_err(MockExamError::from)
        },
        async {
            question_repo::list_flagged_question_ids_by_exam(pool, client_id, exam_id)
                .await
                .map_err(MockExamError::from)
        },
    )?;

    let (Some(exam), Some(mock_exam)) = (exam_opt, mock_opt) else {
        return Err(MockExamError::NotFound {
            exam_id: exam_id.to_string(),
            mock_exam_id: mock_exam_id.to_string(),
        });
    };

    let topic_by_id: HashMap<&str, &TopicRow> =
        topic_rows.iter().map(|t| (t.id.as_str(), t)).collect();
    let answer_by_qid: HashMap<&str, &ReportAnswerRow> = answer_rows
        .iter()
        .map(|a| (a.question_id.as_str(), a))
        .collect();
    let flagged_set: HashSet<&str> = flagged_ids.iter().map(String::as_str).collect();

    let joined =
        report::join_report_questions(mock_questions, &topic_by_id, &answer_by_qid, &flagged_set);

    Ok(report::build_mock_exam_report(exam, mock_exam, joined))
}
