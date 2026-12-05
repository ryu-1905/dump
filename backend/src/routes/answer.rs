use axum::{
    Json, Router,
    extract::{Path, State},
    routing::post,
};

use crate::{
    extractors::ClientId,
    models::{
        answer::{ResetQuestionResponse, SubmitAnswerRequest},
        question::ExamAnswerRecord,
    },
    routes::error::ApiError,
    services,
    state::AppState,
};

/// Question-scoped answer routes merged under `/exam/{id}/question/{question_id}`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/answer",
        post(submit_exam_answer_handler).delete(reset_question_answer_handler),
    )
}

/// `POST /exam/{id}/question/{question_id}/answer` — evaluates and persists a submitted answer.
async fn submit_exam_answer_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path((exam_id, question_id)): Path<(String, String)>,
    Json(payload): Json<SubmitAnswerRequest>,
) -> Result<Json<ExamAnswerRecord>, ApiError> {
    let record =
        services::answer::submit_answer(&state.pool, &exam_id, &client_id, &question_id, &payload)
            .await?;
    Ok(Json(record))
}

/// `DELETE /exam/{id}/question/{question_id}/answer` — resets a single question back to unanswered.
async fn reset_question_answer_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path((exam_id, question_id)): Path<(String, String)>,
) -> Result<Json<ResetQuestionResponse>, ApiError> {
    let response =
        services::answer::reset_question_answer(&state.pool, &exam_id, &client_id, &question_id)
            .await?;
    Ok(Json(response))
}
