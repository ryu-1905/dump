use serde::{Deserialize, Serialize};

/// Response returned by client registration/ensure/rename endpoints.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientInfoResponse {
    pub client_id: String,
}

/// Request body accepted by `PUT /client/id`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameClientRequest {
    pub new_client_id: String,
}

/// Request body accepted by `POST /client/sync`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncClientRequest {
    pub target_client_id: String,
}
