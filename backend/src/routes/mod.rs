pub mod answer;
pub mod client;
pub mod error;
pub mod exam;
pub mod exams;
pub mod image;
pub mod mock_exam;
pub mod note;
pub mod question;

use axum::{Json, Router, routing::get};
use serde_json::{Value, json};

use crate::state::AppState;

async fn health_check() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

/// Builds the top-level Axum router with health check and application routes.
pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health_check))
        .merge(client::router())
        .merge(exam::router())
        .merge(exams::router())
        .merge(image::router())
        .with_state(state)
}
