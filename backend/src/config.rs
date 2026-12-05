use std::{env, num::ParseIntError, path::PathBuf, str::FromStr, time::Duration};

use axum::http::{HeaderValue, Method, header, header::InvalidHeaderValue};
use sqlx::{
    PgPool,
    postgres::{PgConnectOptions, PgPoolOptions},
};
use thiserror::Error;
use tower_http::cors::CorsLayer;
use tracing_subscriber::{EnvFilter, filter::ParseError as EnvFilterParseError, fmt};

use crate::extractors::client_id::CLIENT_ID_HEADER;

/// Detailed PostgreSQL connection failure with masked password.
#[derive(Debug, Error)]
#[non_exhaustive]
#[error("failed to connect to PostgreSQL ({user}:*@{host}:{port}/{database}): {source}")]
pub struct DatabaseConnectError {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub database: String,
    #[source]
    pub source: sqlx::Error,
}

/// Errors returned while loading runtime configuration and initializing connections.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConfigError {
    #[error("missing environment variable `{name}`")]
    MissingEnv { name: &'static str },

    #[error("environment variable `{name}` must not be empty")]
    EmptyEnv { name: &'static str },

    #[error("invalid integer in `{name}`: `{value}` ({source})")]
    InvalidNumber {
        name: &'static str,
        value: String,
        #[source]
        source: ParseIntError,
    },

    #[error("`{name}` must be >= 1, got `{value}`")]
    ZeroNotAllowed { name: &'static str, value: u32 },

    #[error(transparent)]
    Database(#[from] Box<DatabaseConnectError>),

    #[error("CORS_ORIGIN must be a bracketed list like [http://localhost:5173], got `{value}`")]
    InvalidCorsOriginsFormat { value: String },

    #[error("CORS_ORIGIN must contain at least one origin, got `{value}`")]
    EmptyCorsOrigins { value: String },

    #[error("invalid RUST_LOG filter `{value}` ({source})")]
    InvalidLogFilter {
        value: String,
        #[source]
        source: EnvFilterParseError,
    },

    #[error("invalid CORS_ORIGIN header value `{value}` ({source})")]
    InvalidCorsOriginHeader {
        value: String,
        #[source]
        source: InvalidHeaderValue,
    },
}

/// Runtime configuration loaded from environment variables.
#[derive(Debug)]
pub struct Config {
    pub rust_log: String,
    pub db: PgPool,
    pub port: u16,
    pub cors: CorsLayer,
    pub note_max_depth: u32,
    pub image_storage_dir: PathBuf,
}

fn require_env(name: &'static str) -> Result<String, ConfigError> {
    let val = env::var(name).map_err(|_| ConfigError::MissingEnv { name })?;
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Err(ConfigError::EmptyEnv { name });
    }
    Ok(trimmed.to_owned())
}

fn parse_nonzero_int_env<T>(name: &'static str) -> Result<T, ConfigError>
where
    T: FromStr<Err = ParseIntError> + PartialEq + From<u8> + Copy,
    u32: From<T>,
{
    let raw = require_env(name)?;
    let parsed = raw
        .parse::<T>()
        .map_err(|source| ConfigError::InvalidNumber {
            name,
            value: raw,
            source,
        })?;
    if parsed == T::from(0) {
        return Err(ConfigError::ZeroNotAllowed {
            name,
            value: u32::from(parsed),
        });
    }
    Ok(parsed)
}

async fn build_pg_pool() -> Result<PgPool, ConfigError> {
    let host = require_env("PGHOST")?;
    let port: u16 = parse_nonzero_int_env("PGPORT")?;
    let user = require_env("PGUSER")?;
    let password = require_env("PGPASSWORD")?;
    let database = require_env("PGDATABASE")?;
    let max_connections: u32 = parse_nonzero_int_env("PG_MAX_CONNECTIONS")?;

    tracing::debug!(
        %host,
        %port,
        %user,
        password = "*",
        %database,
        max_connections,
        "connecting to PostgreSQL"
    );

    let pg_options = PgConnectOptions::new()
        .host(&host)
        .port(port)
        .username(&user)
        .password(&password)
        .database(&database);

    PgPoolOptions::new()
        .max_connections(max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .idle_timeout(Duration::from_secs(300))
        .max_lifetime(Duration::from_secs(1800))
        .connect_with(pg_options)
        .await
        .map_err(|source| {
            Box::new(DatabaseConnectError {
                host,
                port,
                user,
                database,
                source,
            })
            .into()
        })
}

fn parse_cors_origins(raw_env: &str) -> Result<Vec<String>, ConfigError> {
    let inner = raw_env
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .ok_or_else(|| ConfigError::InvalidCorsOriginsFormat {
            value: raw_env.to_owned(),
        })?;

    Ok(inner
        .split(',')
        .map(|part| part.trim().to_owned())
        .filter(|s| !s.is_empty())
        .collect())
}

fn build_cors_layer() -> Result<CorsLayer, ConfigError> {
    let raw_env = require_env("CORS_ORIGIN")?;
    let raw_origins = parse_cors_origins(&raw_env)?;

    let origins = raw_origins
        .iter()
        .map(|raw| {
            HeaderValue::from_str(raw).map_err(|source| ConfigError::InvalidCorsOriginHeader {
                value: raw.clone(),
                source,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

    if origins.is_empty() {
        return Err(ConfigError::EmptyCorsOrigins { value: raw_env });
    }

    tracing::debug!(?origins, "configured CORS origins");

    Ok(CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, CLIENT_ID_HEADER]))
}

fn init_tracing() -> Result<String, ConfigError> {
    let rust_log = require_env("RUST_LOG")?;
    let env_filter =
        EnvFilter::try_new(&rust_log).map_err(|source| ConfigError::InvalidLogFilter {
            value: rust_log.clone(),
            source,
        })?;
    let _ = fmt().with_env_filter(env_filter).try_init();
    tracing::debug!(%rust_log, "initialized tracing");
    Ok(rust_log)
}

impl Config {
    /// Loads configuration from process environment variables (after `.env` is loaded).
    pub async fn from_env() -> Result<Self, ConfigError> {
        let rust_log = init_tracing()?;
        let db = build_pg_pool().await?;
        let port: u16 = parse_nonzero_int_env("BACKEND_PORT")?;
        tracing::debug!(backend_port = port, "loaded server port");
        let cors = build_cors_layer()?;
        let note_max_depth: u32 = parse_nonzero_int_env("NOTE_MAX_DEPTH")?;
        tracing::debug!(note_max_depth, "loaded note max depth");
        let image_storage_dir = PathBuf::from(require_env("IMAGE_STORAGE_DIR")?);
        tracing::debug!(?image_storage_dir, "loaded image storage directory");

        Ok(Self {
            rust_log,
            db,
            port,
            cors,
            note_max_depth,
            image_storage_dir,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn database_error_masks_password_with_single_asterisk() {
        let err = DatabaseConnectError {
            host: "localhost".to_string(),
            port: 5432,
            user: "postgres".to_string(),
            database: "dump_db".to_string(),
            source: sqlx::Error::PoolTimedOut,
        };
        let rendered = err.to_string();
        assert!(rendered.contains("postgres:*@localhost:5432/dump_db"));
        assert!(!format!("{err:?}").contains("secret"));
    }

    #[test]
    fn parses_cors_origins_correctly() {
        assert_eq!(
            parse_cors_origins("[http://localhost:5173, https://example.com]").unwrap(),
            vec!["http://localhost:5173", "https://example.com"]
        );
        assert!(parse_cors_origins("[]").unwrap().is_empty());
        assert!(matches!(
            parse_cors_origins("http://localhost:5173"),
            Err(ConfigError::InvalidCorsOriginsFormat { .. })
        ));
    }
}
