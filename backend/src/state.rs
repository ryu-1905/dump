use sqlx::PgPool;

/// Shared application state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub note_max_depth: u32,
}

impl AppState {
    /// Creates a new `AppState` wrapping the PostgreSQL connection pool and runtime settings.
    pub fn new(pool: PgPool, note_max_depth: u32) -> Self {
        Self {
            pool,
            note_max_depth,
        }
    }
}
