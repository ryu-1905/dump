use axum::{
    Json, Router,
    extract::State,
    routing::{post, put},
};

use crate::{
    extractors::ClientId,
    models::client::{ClientInfoResponse, RenameClientRequest, SyncClientRequest},
    routes::error::ApiError,
    services::client as client_service,
    state::AppState,
};

/// Client identity routes.
pub fn router() -> Router<AppState> {
    Router::new().nest(
        "/client",
        Router::new()
            .route("/register", post(register_client_handler))
            .route("/exist", post(exist_client_handler))
            .route("/id", put(rename_client_handler))
            .route("/sync", post(sync_client_handler)),
    )
}

/// `POST /client/register` — generates and registers a new unique client ID.
async fn register_client_handler(
    State(state): State<AppState>,
) -> Result<Json<ClientInfoResponse>, ApiError> {
    let info = client_service::register_client(&state.pool).await?;
    Ok(Json(info))
}

/// `POST /client/exist` — verifies an existing client ID is recorded in PostgreSQL.
async fn exist_client_handler(
    State(state): State<AppState>,
    ClientId(client_id): ClientId,
) -> Result<Json<ClientInfoResponse>, ApiError> {
    let info = client_service::exist(&state.pool, &client_id).await?;
    Ok(Json(info))
}

/// `PUT /client/id` — renames the client ID if the requested new ID is not taken.
async fn rename_client_handler(
    State(state): State<AppState>,
    ClientId(old_client_id): ClientId,
    Json(payload): Json<RenameClientRequest>,
) -> Result<Json<ClientInfoResponse>, ApiError> {
    let info =
        client_service::rename_client(&state.pool, &old_client_id, &payload.new_client_id).await?;
    Ok(Json(info))
}

/// `POST /client/sync` — verifies `targetClientId` exists, deletes current client data, and switches ID.
async fn sync_client_handler(
    State(state): State<AppState>,
    ClientId(current_client_id): ClientId,
    Json(payload): Json<SyncClientRequest>,
) -> Result<Json<ClientInfoResponse>, ApiError> {
    let info =
        client_service::sync_client(&state.pool, &current_client_id, &payload.target_client_id)
            .await?;
    Ok(Json(info))
}
