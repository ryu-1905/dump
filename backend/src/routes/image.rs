use axum::{
    Router,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};

use crate::{
    routes::error::ApiError,
    services::{self, image::ImageResult},
    state::AppState,
};

const CACHE_CONTROL_VALUE: HeaderValue = HeaderValue::from_static("public, max-age=86400");
const NOSNIFF_VALUE: HeaderValue = HeaderValue::from_static("nosniff");
const SANDBOX_CSP_VALUE: HeaderValue = HeaderValue::from_static("sandbox");

/// Public image-serving routes mounted under `/image`.
pub fn router() -> Router<AppState> {
    Router::new().nest(
        "/image",
        Router::new().route("/{id}", get(get_image_handler)),
    )
}

/// `GET /image/{id}` — reads an image file from disk and streams it with caching and security headers.
async fn get_image_handler(
    State(state): State<AppState>,
    Path(image_id): Path<String>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let if_none_match = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok());

    let payload = match services::image::get_image_file(
        &state.pool,
        &state.image_storage_dir,
        &image_id,
        if_none_match,
    )
    .await?
    {
        ImageResult::NotModified { etag } => {
            let etag_header = HeaderValue::from_str(&etag)
                .unwrap_or_else(|_| HeaderValue::from_static("W/\"0\""));
            return Ok((
                StatusCode::NOT_MODIFIED,
                [
                    (header::ETAG, etag_header),
                    (header::CACHE_CONTROL, CACHE_CONTROL_VALUE),
                ],
            )
                .into_response());
        }
        ImageResult::Ok(payload) => payload,
    };

    let etag_header = HeaderValue::from_str(&payload.etag)
        .unwrap_or_else(|_| HeaderValue::from_static("W/\"0\""));

    let content_type = HeaderValue::from_str(&payload.mime_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, CACHE_CONTROL_VALUE),
            (header::ETAG, etag_header),
            (header::X_CONTENT_TYPE_OPTIONS, NOSNIFF_VALUE),
            (header::CONTENT_SECURITY_POLICY, SANDBOX_CSP_VALUE),
        ],
        payload.bytes,
    )
        .into_response())
}
