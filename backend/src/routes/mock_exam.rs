use axum::{
    Json, Router,
    extract::{Path, State},
    routing::get,
};

use crate::{
    extractors::ClientId, models::mock_exam::MockExamReport, routes::error::ApiError, services,
    state::AppState,
};

/// Mock exam sub-router mounted under `/exam/{id}`.
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/{id}/mock/{mock_exam_id}/report",
        get(get_mock_exam_report),
    )
}

/// `GET /exam/{id}/mock/{mock_exam_id}/report` — computes and returns the score report for a mock exam.
async fn get_mock_exam_report(
    State(state): State<AppState>,
    Path((exam_id, mock_exam_id)): Path<(String, String)>,
    ClientId(client_id): ClientId,
) -> Result<Json<MockExamReport>, ApiError> {
    let report =
        services::mock_exam::get_report(&state.pool, &exam_id, &client_id, &mock_exam_id).await?;
    Ok(Json(report))
}
