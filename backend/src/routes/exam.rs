use axum::{
    Json, Router,
    extract::{Path, Query, State},
    routing::{delete, get},
};

use crate::{
    extractors::ClientId,
    models::exam::{ExamDetail, ResetExamQuery, ResetExamResponse},
    routes::{error::ApiError, mock_exam, question},
    services,
    state::AppState,
};

/// Single-exam routes mounted under `/exam`.
pub fn router() -> Router<AppState> {
    Router::new().nest(
        "/exam",
        Router::new()
            .route("/{id}", get(get_exam_overview_handler))
            .route("/{id}/answers", delete(reset_exam_progress_handler))
            .merge(question::router())
            .merge(mock_exam::router()),
    )
}

/// `GET /exam/{id}` — returns full exam overview and per-topic progress.
async fn get_exam_overview_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path(exam_id): Path<String>,
) -> Result<Json<ExamDetail>, ApiError> {
    let detail = services::exam::get_exam_overview(&state.pool, &exam_id, &client_id).await?;
    Ok(Json(detail))
}

/// `DELETE /exam/{id}/answers` — resets answers/progress for an exam (or scoped subset); review flags are preserved.
async fn reset_exam_progress_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Path(exam_id): Path<String>,
    Query(query): Query<ResetExamQuery>,
) -> Result<Json<ResetExamResponse>, ApiError> {
    let response =
        services::answer::reset_exam_progress(&state.pool, &exam_id, &client_id, &query).await?;
    Ok(Json(response))
}
