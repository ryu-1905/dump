use axum::{
    Json, Router,
    extract::{Path, State},
    routing::{get, patch, post},
};

use crate::{
    extractors::ClientId,
    models::note::{
        CreateQuestionNoteRequest, DeleteQuestionNoteResponse, QuestionNote, QuestionNotesResponse,
        UpdateQuestionNoteRequest, VoteNoteRequest, VoteNoteResponse,
    },
    routes::error::ApiError,
    services,
    state::AppState,
};

/// Question-scoped note routes merged under `/exam/{id}/question/{question_id}`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/notes",
            get(list_question_notes).post(create_question_note),
        )
        .route(
            "/notes/{note_id}",
            patch(update_question_note).delete(delete_question_note),
        )
        .route("/notes/{note_id}/vote", post(vote_question_note))
}

/// `GET /exam/{id}/question/{question_id}/notes` — lists notes and nested replies ordered by score.
async fn list_question_notes(
    State(state): State<AppState>,
    Path((exam_id, question_id)): Path<(String, String)>,
    ClientId(client_id): ClientId,
) -> Result<Json<QuestionNotesResponse>, ApiError> {
    let res = services::note::list_notes(
        &state.pool,
        &exam_id,
        &client_id,
        &question_id,
        state.note_max_depth,
    )
    .await?;
    Ok(Json(res))
}

/// `POST /exam/{id}/question/{question_id}/notes` — creates a root note or nested reply.
async fn create_question_note(
    State(state): State<AppState>,
    Path((exam_id, question_id)): Path<(String, String)>,
    ClientId(client_id): ClientId,
    Json(body): Json<CreateQuestionNoteRequest>,
) -> Result<Json<QuestionNote>, ApiError> {
    let note = services::note::create_note(
        &state.pool,
        &exam_id,
        &client_id,
        &question_id,
        &body,
        state.note_max_depth,
    )
    .await?;
    Ok(Json(note))
}

/// `PATCH /exam/{id}/question/{question_id}/notes/{note_id}` — updates a note owned by the client.
async fn update_question_note(
    State(state): State<AppState>,
    Path((exam_id, question_id, note_id)): Path<(String, String, i64)>,
    ClientId(client_id): ClientId,
    Json(body): Json<UpdateQuestionNoteRequest>,
) -> Result<Json<QuestionNote>, ApiError> {
    let note = services::note::update_note(
        &state.pool,
        &exam_id,
        &client_id,
        &question_id,
        note_id,
        &body,
    )
    .await?;
    Ok(Json(note))
}

/// `DELETE /exam/{id}/question/{question_id}/notes/{note_id}` — deletes a note owned by the client.
async fn delete_question_note(
    State(state): State<AppState>,
    Path((exam_id, question_id, note_id)): Path<(String, String, i64)>,
    ClientId(client_id): ClientId,
) -> Result<Json<DeleteQuestionNoteResponse>, ApiError> {
    let res = services::note::delete_note(&state.pool, &exam_id, &client_id, &question_id, note_id)
        .await?;
    Ok(Json(res))
}

/// `POST /exam/{id}/question/{question_id}/notes/{note_id}/vote` — upvotes, downvotes, or clears a vote.
async fn vote_question_note(
    State(state): State<AppState>,
    Path((exam_id, question_id, note_id)): Path<(String, String, i64)>,
    ClientId(client_id): ClientId,
    Json(body): Json<VoteNoteRequest>,
) -> Result<Json<VoteNoteResponse>, ApiError> {
    let res = services::note::vote_note(
        &state.pool,
        &exam_id,
        &client_id,
        &question_id,
        note_id,
        &body,
    )
    .await?;
    Ok(Json(res))
}
