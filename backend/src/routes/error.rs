use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

use crate::{
    extractors::client_id::ClientIdError,
    repositories::client::ClientRepoError,
    services::{
        answer::AnswerError, client::ClientError, exam::ExamError, image::ImageError,
        mock_exam::MockExamError, note::NoteError, question::QuestionError,
    },
};

/// HTTP-layer error mapped to status codes and `{ "error": "..." }` JSON responses.
#[derive(Debug)]
pub enum ApiError {
    BadRequest(String),
    Forbidden(String),
    NotFound(String),
    Conflict(String),
    Internal(String),
}

fn map_client_repo_error(err: ClientRepoError) -> ApiError {
    match err {
        ClientRepoError::AlreadyExists { .. } => ApiError::Conflict(err.to_string()),
        ClientRepoError::NotFound { .. } => ApiError::NotFound(err.to_string()),
        ClientRepoError::Database(db_err) => {
            ApiError::Internal(format!("database query failed: {db_err:?}"))
        }
    }
}

impl From<ClientIdError> for ApiError {
    fn from(err: ClientIdError) -> Self {
        Self::BadRequest(err.to_string())
    }
}

impl From<ClientError> for ApiError {
    fn from(err: ClientError) -> Self {
        match err {
            ClientError::InvalidId(inner) => inner.into(),
            ClientError::AlreadyExists { .. } => Self::Conflict(err.to_string()),
            ClientError::NotFound { .. } => Self::NotFound(err.to_string()),
            ClientError::IdAllocationFailed { .. } => Self::Internal(err.to_string()),
            ClientError::Database(db_err) => {
                Self::Internal(format!("database query failed: {db_err:?}"))
            }
        }
    }
}

impl From<ExamError> for ApiError {
    fn from(err: ExamError) -> Self {
        match err {
            ExamError::InvalidPage { .. }
            | ExamError::InvalidLimit { .. }
            | ExamError::InvalidStatusFilter { .. } => Self::BadRequest(err.to_string()),
            ExamError::NotFound { .. } => Self::NotFound(err.to_string()),
            ExamError::Database(_)
            | ExamError::AnswerRepo(_)
            | ExamError::QuestionRepo(_)
            | ExamError::MockExamRepo(_) => {
                Self::Internal(format!("database query failed: {err:?}"))
            }
        }
    }
}

impl From<MockExamError> for ApiError {
    fn from(err: MockExamError) -> Self {
        match err {
            MockExamError::NotFound { .. } => Self::NotFound(err.to_string()),
            MockExamError::Repository(_)
            | MockExamError::ExamRepo(_)
            | MockExamError::AnswerRepo(_)
            | MockExamError::QuestionRepo(_) => {
                Self::Internal(format!("database query failed: {err:?}"))
            }
        }
    }
}

impl From<NoteError> for ApiError {
    fn from(err: NoteError) -> Self {
        match err {
            NoteError::EmptyQuestionId
            | NoteError::InvalidContentLength { .. }
            | NoteError::ReplyNestingTooDeep { .. }
            | NoteError::InvalidVote { .. } => Self::BadRequest(err.to_string()),
            NoteError::Forbidden { .. } => Self::Forbidden(err.to_string()),
            NoteError::QuestionNotFound { .. }
            | NoteError::ParentNoteNotFound { .. }
            | NoteError::NoteNotFound { .. } => Self::NotFound(err.to_string()),
            NoteError::ClientRepo(inner) => map_client_repo_error(inner),
            NoteError::Database(_) | NoteError::NoteRepo(_) | NoteError::QuestionRepo(_) => {
                Self::Internal(format!("database query failed: {err:?}"))
            }
        }
    }
}

impl From<ImageError> for ApiError {
    fn from(err: ImageError) -> Self {
        match err {
            ImageError::NotFound { .. } | ImageError::FileNotFound { .. } => {
                Self::NotFound(err.to_string())
            }
            ImageError::InvalidPath { .. } | ImageError::Io { .. } | ImageError::Repo(_) => {
                Self::Internal(format!("failed to load image: {err:?}"))
            }
        }
    }
}

impl From<QuestionError> for ApiError {
    fn from(err: QuestionError) -> Self {
        match err {
            QuestionError::InvalidQueryIndex { .. }
            | QuestionError::InvalidFilter(_)
            | QuestionError::InvalidScope(_)
            | QuestionError::EmptyQuestionId => Self::BadRequest(err.to_string()),
            QuestionError::NoMatchingQuestions | QuestionError::QuestionNotFound { .. } => {
                Self::NotFound(err.to_string())
            }
            QuestionError::Exam(exam_err) => exam_err.into(),
            QuestionError::ClientRepo(inner) => map_client_repo_error(inner),
            QuestionError::Database(_)
            | QuestionError::AnswerRepo(_)
            | QuestionError::QuestionRepo(_)
            | QuestionError::ExamRepo(_)
            | QuestionError::MockExamRepo(_) => {
                Self::Internal(format!("database query failed: {err:?}"))
            }
        }
    }
}

impl From<AnswerError> for ApiError {
    fn from(err: AnswerError) -> Self {
        match err {
            AnswerError::EmptyQuestionId
            | AnswerError::InvalidScope(_)
            | AnswerError::SimulationNotGradable { .. }
            | AnswerError::InvalidAnswerFormat { .. }
            | AnswerError::InvalidOptionId { .. }
            | AnswerError::DuplicateOptionId { .. }
            | AnswerError::DuplicateMappingKey { .. }
            | AnswerError::SingleChoiceCountInvalid { .. }
            | AnswerError::MultipleChoiceCountInvalid { .. }
            | AnswerError::InvalidSlotId { .. }
            | AnswerError::InvalidSlotChoiceId { .. }
            | AnswerError::IncompleteHotspot { .. }
            | AnswerError::InvalidTargetId { .. }
            | AnswerError::InvalidPoolId { .. }
            | AnswerError::PoolItemNotReusable { .. }
            | AnswerError::IncompleteDragDrop { .. } => Self::BadRequest(err.to_string()),
            AnswerError::ExamNotFound { .. } | AnswerError::QuestionNotFound { .. } => {
                Self::NotFound(err.to_string())
            }
            AnswerError::ClientRepo(inner) => map_client_repo_error(inner),
            AnswerError::MissingOrInvalidAnswerKey { .. }
            | AnswerError::InvalidQuestionSpec { .. } => {
                Self::Internal(format!("question configuration error: {err}"))
            }
            AnswerError::Database(_)
            | AnswerError::AnswerRepo(_)
            | AnswerError::ExamRepo(_)
            | AnswerError::QuestionRepo(_)
            | AnswerError::MockExamRepo(_) => {
                Self::Internal(format!("database query failed: {err:?}"))
            }
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            Self::Forbidden(msg) => (StatusCode::FORBIDDEN, msg),
            Self::NotFound(msg) => (StatusCode::NOT_FOUND, msg),
            Self::Conflict(msg) => (StatusCode::CONFLICT, msg),
            Self::Internal(cause) => {
                tracing::error!(error = %cause, "request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_string(),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_domain_errors_to_expected_http_statuses() {
        assert_eq!(
            ApiError::from(ClientIdError::MissingHeader)
                .into_response()
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            ApiError::from(NoteError::Forbidden { note_id: 1 })
                .into_response()
                .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            ApiError::from(ExamError::NotFound {
                exam_id: "e1".to_string()
            })
            .into_response()
            .status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            ApiError::from(ClientError::AlreadyExists {
                client_id: "c1".to_string()
            })
            .into_response()
            .status(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            ApiError::from(AnswerError::MissingOrInvalidAnswerKey {
                question_id: "q1".to_string()
            })
            .into_response()
            .status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }
}
