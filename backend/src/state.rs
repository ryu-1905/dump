use std::path::PathBuf;

use sqlx::PgPool;

/// Shared application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub note_max_depth: u32,
    pub image_storage_dir: PathBuf,
}

impl AppState {
    /// Creates a new `AppState` wrapping the PostgreSQL connection pool and runtime settings.
    pub fn new(pool: PgPool, note_max_depth: u32, image_storage_dir: PathBuf) -> Self {
        Self {
            pool,
            note_max_depth,
            image_storage_dir,
        }
    }
}
