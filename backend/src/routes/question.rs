use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{get, put},
};

use crate::{
    extractors::ClientId,
    models::question::{ExamQuestionPayload, ExamQuestionQuery, FlagQuestionResponse},
    routes::{answer, error::ApiError, note},
    services,
    state::AppState,
};

/// Question routes merged under `/exam`, nesting question-scoped flag, answer, and note routes.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/{id}/questions", get(get_exam_question_handler))
        .nest(
            "/{id}/question/{question_id}",
            Router::new()
                .route(
                    "/flag",
                    put(flag_question_handler).delete(unflag_question_handler),
                )
                .merge(answer::router())
                .merge(note::router()),
        )
}

/// `GET /exam/{id}/questions` — loads one question in scope and updates `lastQuestionIndex` for full-exam browsing.
async fn get_exam_question_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path(exam_id): Path<String>,
    Query(query): Query<ExamQuestionQuery>,
) -> Result<Json<ExamQuestionPayload>, ApiError> {
    let payload =
        services::question::get_question(&state.pool, &exam_id, &client_id, &query).await?;
    Ok(Json(payload))
}

/// `PUT /exam/{id}/question/{question_id}/flag` — marks a question for review (works before or after answering).
async fn flag_question_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path((exam_id, question_id)): Path<(String, String)>,
) -> Result<Json<FlagQuestionResponse>, ApiError> {
    let response =
        services::question::flag_question(&state.pool, &exam_id, &client_id, &question_id).await?;
    Ok(Json(response))
}

/// `DELETE /exam/{id}/question/{question_id}/flag` — removes a question's review flag.
async fn unflag_question_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path((exam_id, question_id)): Path<(String, String)>,
) -> Result<Json<FlagQuestionResponse>, ApiError> {
    let response =
        services::question::unflag_question(&state.pool, &exam_id, &client_id, &question_id)
            .await?;
    Ok(Json(response))
}
