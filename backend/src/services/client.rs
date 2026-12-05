use sqlx::PgPool;
use thiserror::Error;

use crate::{
    extractors::{client_id::ClientIdError, validate_client_id},
    models::client::ClientInfoResponse,
    repositories::client::{self as client_repo, ClientRepoError},
};

const MAX_ID_ATTEMPTS: u8 = 8;

/// Domain errors for client identity operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ClientError {
    #[error(transparent)]
    InvalidId(#[from] ClientIdError),

    #[error("client ID '{client_id}' already exists")]
    AlreadyExists { client_id: String },

    #[error("client ID '{client_id}' not found")]
    NotFound { client_id: String },

    #[error("failed to allocate a unique client ID after {attempts} attempts")]
    IdAllocationFailed { attempts: u8 },

    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
}

impl From<ClientRepoError> for ClientError {
    fn from(err: ClientRepoError) -> Self {
        match err {
            ClientRepoError::AlreadyExists { client_id } => Self::AlreadyExists { client_id },
            ClientRepoError::NotFound { client_id } => Self::NotFound { client_id },
            ClientRepoError::Database(db_err) => Self::Database(db_err),
        }
    }
}

/// Generates and registers a new unique UUID v4 client ID.
pub async fn register_client(pool: &PgPool) -> Result<ClientInfoResponse, ClientError> {
    // Retry up to `MAX_ID_ATTEMPTS` times in case `ON CONFLICT DO NOTHING` skips a rare UUID collision.
    for attempt in 1..=MAX_ID_ATTEMPTS {
        if let Some(inserted) = client_repo::insert_generated(pool).await? {
            tracing::debug!(client_id = %inserted, attempt, "registered new client");
            return Ok(ClientInfoResponse {
                client_id: inserted,
            });
        }
        tracing::warn!(
            attempt,
            max_attempts = MAX_ID_ATTEMPTS,
            "generated client ID collided, retrying"
        );
    }

    tracing::error!(
        attempts = MAX_ID_ATTEMPTS,
        "failed to allocate a unique client ID"
    );
    Err(ClientError::IdAllocationFailed {
        attempts: MAX_ID_ATTEMPTS,
    })
}

/// Verifies that an existing client ID is recorded in PostgreSQL.
pub async fn exist(pool: &PgPool, client_id: &str) -> Result<ClientInfoResponse, ClientError> {
    if !client_repo::exists(pool, client_id).await? {
        tracing::warn!(%client_id, "client ID not found");
        return Err(ClientError::NotFound {
            client_id: client_id.to_string(),
        });
    }
    tracing::debug!(%client_id, "verified client ID exists");
    Ok(ClientInfoResponse {
        client_id: client_id.to_string(),
    })
}

/// Validates `raw_new_id` and renames `old_client_id` to it if not already taken.
pub async fn rename_client(
    pool: &PgPool,
    old_client_id: &str,
    raw_new_id: &str,
) -> Result<ClientInfoResponse, ClientError> {
    let new_client_id = validate_client_id(raw_new_id)
        .inspect_err(|err| tracing::warn!(error = %err, "invalid new client ID"))?;
    if old_client_id == new_client_id {
        if !client_repo::exists(pool, old_client_id).await? {
            return Err(ClientError::NotFound {
                client_id: old_client_id.to_string(),
            });
        }
        tracing::debug!(%new_client_id, "client ID unchanged, verified existence");
        return Ok(ClientInfoResponse {
            client_id: new_client_id,
        });
    }
    tracing::debug!(%old_client_id, %new_client_id, "renaming client ID");
    client_repo::rename(pool, old_client_id, &new_client_id)
        .await
        .inspect_err(
            |err| tracing::warn!(%old_client_id, %new_client_id, error = %err, "failed to rename client ID"),
        )?;
    Ok(ClientInfoResponse {
        client_id: new_client_id,
    })
}

/// Validates `raw_target_id`, atomically merges non-conflicting progress/answers/flags/notes/votes into `target_client_id`, and deletes `current_client_id`.
pub async fn sync_client(
    pool: &PgPool,
    current_client_id: &str,
    raw_target_id: &str,
) -> Result<ClientInfoResponse, ClientError> {
    let target_client_id = validate_client_id(raw_target_id)
        .inspect_err(|err| tracing::warn!(error = %err, "invalid target client ID"))?;

    if current_client_id == target_client_id {
        return exist(pool, &target_client_id).await;
    }

    tracing::debug!(%current_client_id, %target_client_id, "syncing client ID");
    let mut tx = pool.begin().await?;
    let locked_ids =
        client_repo::lock_clients_for_update(&mut tx, current_client_id, &target_client_id).await?;
    if !locked_ids.iter().any(|id| id == &target_client_id) {
        return Err(ClientError::NotFound {
            client_id: target_client_id,
        });
    }

    client_repo::transfer_answers(&mut tx, current_client_id, &target_client_id).await?;
    client_repo::transfer_flags(&mut tx, current_client_id, &target_client_id).await?;
    client_repo::transfer_progress(&mut tx, current_client_id, &target_client_id).await?;
    client_repo::transfer_notes(&mut tx, current_client_id, &target_client_id).await?;
    client_repo::transfer_votes(&mut tx, current_client_id, &target_client_id).await?;
    client_repo::delete(&mut tx, current_client_id).await?;
    tx.commit().await?;

    Ok(ClientInfoResponse {
        client_id: target_client_id,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_client_repo_errors() {
        assert!(matches!(
            ClientError::from(ClientRepoError::AlreadyExists {
                client_id: "c1".to_string()
            }),
            ClientError::AlreadyExists { .. }
        ));
        assert!(matches!(
            ClientError::from(ClientRepoError::NotFound {
                client_id: "c1".to_string()
            }),
            ClientError::NotFound { .. }
        ));
    }
}
