use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};

use crate::{
    extractors::ClientId,
    models::exam::{ExamListQuery, PaginatedExamsResponse},
    routes::error::ApiError,
    services,
    state::AppState,
};

/// Multi-exam catalog routes mounted under `/exams`.
pub fn router() -> Router<AppState> {
    Router::new().nest("/exams", Router::new().route("/", get(list_exams_handler)))
}

/// `GET /exams` — returns paginated exam summaries with client progress.
async fn list_exams_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
    Query(query): Query<ExamListQuery>,
) -> Result<Json<PaginatedExamsResponse>, ApiError> {
    let response = services::exam::list_exams(&state.pool, &client_id, &query).await?;
    Ok(Json(response))
}
