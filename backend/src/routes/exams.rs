use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{delete, get, post, put},
};

use crate::{
    error::AppError,
    models::exam::{
        ClientInfoResponse, CreateQuestionNoteRequest, DeleteQuestionNoteResponse,
        ExamAnswerRecord, ExamDetail, ExamListQuery, ExamQuestionPayload, ExamQuestionQuery,
        FlagQuestionRequest, FlagQuestionResponse, MockExamReport, NormalizedExamListParams,
        PaginatedExamsResponse, QuestionFilter, QuestionNote, QuestionType, RenameClientRequest,
        ResetExamQuery, ResetExamResponse, ResetQuestionResponse, SubmitAnswerRequest,
        SyncClientRequest, UpdateQuestionNoteRequest, VoteNoteRequest, VoteNoteResponse,
    },
    repositories::exam_repo,
    state::AppState,
};

const CLIENT_ID_HEADER: &str = "x-client-id";

/// Validates a client ID (`3..=64` ASCII alphanumeric, `-`, or `_` characters).
fn validate_client_id(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.len() < 3 || trimmed.len() > 64 {
        return Err(AppError::BadRequest(
            "client ID must be between 3 and 64 characters".to_string(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(AppError::BadRequest(
            "client ID may only contain letters, numbers, '-' and '_'".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

/// Parses optional `X-Client-Id` header; rejects malformed non-empty values with 400.
fn parse_optional_client_id(headers: &HeaderMap) -> Result<Option<String>, AppError> {
    let Some(value) = headers.get(CLIENT_ID_HEADER) else {
        return Ok(None);
    };

    let raw = value
        .to_str()
        .map_err(|_| AppError::BadRequest("invalid X-Client-Id header encoding".to_string()))?
        .trim();

    if raw.is_empty() {
        return Ok(None);
    }

    Ok(Some(validate_client_id(raw)?))
}

/// Requires a valid `X-Client-Id` header.
fn require_client_id(headers: &HeaderMap) -> Result<String, AppError> {
    parse_optional_client_id(headers)?
        .ok_or_else(|| AppError::BadRequest("missing X-Client-Id header".to_string()))
}

/// `GET /api/exams` — returns paginated exam summaries with optional client progress.
async fn list_exams_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ExamListQuery>,
) -> Result<Json<PaginatedExamsResponse>, AppError> {
    let client_id = parse_optional_client_id(&headers)?;
    let params = NormalizedExamListParams::try_from(query)?;
    let response = exam_repo::list_exams(&state.pool, client_id.as_deref(), &params).await?;
    Ok(Json(response))
}

/// `GET /api/exams/{id}` — returns full exam overview and per-topic progress.
async fn get_exam_overview_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exam_id): Path<String>,
) -> Result<Json<ExamDetail>, AppError> {
    let client_id = parse_optional_client_id(&headers)?;
    let detail = exam_repo::get_exam_overview(&state.pool, &exam_id, client_id.as_deref()).await?;
    Ok(Json(detail))
}

/// `GET /api/exams/{id}/questions` — loads one question in scope and updates `lastQuestionIndex`.
async fn get_exam_question_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exam_id): Path<String>,
    Query(query): Query<ExamQuestionQuery>,
) -> Result<Json<ExamQuestionPayload>, AppError> {
    let client_id = parse_optional_client_id(&headers)?;

    if let Some(q) = query.q
        && q < 1
    {
        return Err(AppError::BadRequest(
            "query parameter 'q' must be >= 1".to_string(),
        ));
    }

    let topic_id = query
        .topic
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let case_study_id = query
        .case_study
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let question_type = QuestionType::parse(query.question_type.as_deref())?;
    let mock_exam_id = query
        .mock_exam
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let filter = QuestionFilter::parse(query.filter.as_deref())?;

    let payload = exam_repo::get_exam_question(
        &state.pool,
        &exam_id,
        client_id.as_deref(),
        topic_id,
        case_study_id,
        question_type,
        mock_exam_id,
        filter,
        query.q,
    )
    .await?;
    Ok(Json(payload))
}

/// `POST /api/exams/{id}/answers` — evaluates and persists a submitted answer.
async fn submit_exam_answer_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exam_id): Path<String>,
    Json(payload): Json<SubmitAnswerRequest>,
) -> Result<Json<ExamAnswerRecord>, AppError> {
    let client_id = parse_optional_client_id(&headers)?;

    if payload.question_id.trim().is_empty() {
        return Err(AppError::BadRequest(
            "questionId must not be empty".to_string(),
        ));
    }
    if payload.question_index < 1 {
        return Err(AppError::BadRequest(
            "questionIndex must be >= 1".to_string(),
        ));
    }

    let record =
        exam_repo::submit_exam_answer(&state.pool, &exam_id, client_id.as_deref(), &payload)
            .await?;
    Ok(Json(record))
}

/// `PUT /api/exams/{id}/flags` — marks a question for review (works before or after answering).
async fn flag_question_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exam_id): Path<String>,
    Json(payload): Json<FlagQuestionRequest>,
) -> Result<Json<FlagQuestionResponse>, AppError> {
    let client_id = require_client_id(&headers)?;

    if payload.question_id.trim().is_empty() {
        return Err(AppError::BadRequest(
            "questionId must not be empty".to_string(),
        ));
    }
    if payload.question_index < 1 {
        return Err(AppError::BadRequest(
            "questionIndex must be >= 1".to_string(),
        ));
    }

    let response = exam_repo::flag_question(&state.pool, &exam_id, &client_id, &payload).await?;
    Ok(Json(response))
}

/// `DELETE /api/exams/{id}/flags/{question_id}` — removes a question's review flag.
async fn unflag_question_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id)): Path<(String, String)>,
) -> Result<Json<FlagQuestionResponse>, AppError> {
    let client_id = require_client_id(&headers)?;

    if question_id.trim().is_empty() {
        return Err(AppError::BadRequest(
            "questionId must not be empty".to_string(),
        ));
    }

    let response =
        exam_repo::unflag_question(&state.pool, &exam_id, &client_id, &question_id).await?;
    Ok(Json(response))
}

/// `DELETE /api/exams/{id}/answers/{question_id}` — resets a single question back to unanswered.
async fn reset_question_answer_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id)): Path<(String, String)>,
) -> Result<Json<ResetQuestionResponse>, AppError> {
    let client_id = require_client_id(&headers)?;

    if question_id.trim().is_empty() {
        return Err(AppError::BadRequest(
            "questionId must not be empty".to_string(),
        ));
    }

    let response =
        exam_repo::reset_question_answer(&state.pool, &exam_id, &client_id, &question_id).await?;
    Ok(Json(response))
}

/// `DELETE /api/exams/{id}/answers` — resets answers/progress for an exam (or just answers in the requested scope).
async fn reset_exam_progress_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(exam_id): Path<String>,
    Query(query): Query<ResetExamQuery>,
) -> Result<Json<ResetExamResponse>, AppError> {
    let client_id = require_client_id(&headers)?;
    let topic_id = query
        .topic
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let case_study_id = query
        .case_study
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let question_type = QuestionType::parse(query.question_type.as_deref())?;
    let mock_exam_id = query
        .mock_exam
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let response = exam_repo::reset_exam_progress(
        &state.pool,
        &exam_id,
        &client_id,
        topic_id,
        case_study_id,
        question_type,
        mock_exam_id,
    )
    .await?;
    Ok(Json(response))
}

/// `GET /api/exams/{id}/questions/{question_id}/notes` — lists all users' notes for a question.
async fn list_question_notes_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id)): Path<(String, String)>,
) -> Result<Json<Vec<QuestionNote>>, AppError> {
    let client_id = parse_optional_client_id(&headers)?;
    let notes =
        exam_repo::list_question_notes(&state.pool, &exam_id, &question_id, client_id.as_deref())
            .await?;
    Ok(Json(notes))
}

/// `POST /api/exams/{id}/questions/{question_id}/notes` — adds a community note by `X-Client-Id`.
async fn create_question_note_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id)): Path<(String, String)>,
    Json(payload): Json<CreateQuestionNoteRequest>,
) -> Result<Json<QuestionNote>, AppError> {
    let client_id = require_client_id(&headers)?;
    let note = exam_repo::create_question_note(
        &state.pool,
        &exam_id,
        &question_id,
        &client_id,
        &payload.content,
        payload.parent_id,
    )
    .await?;
    Ok(Json(note))
}

/// `PUT /api/exams/{id}/questions/{question_id}/notes/{note_id}` — edits a note owned by `X-Client-Id`.
async fn update_question_note_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id, note_id)): Path<(String, String, i64)>,
    Json(payload): Json<UpdateQuestionNoteRequest>,
) -> Result<Json<QuestionNote>, AppError> {
    let client_id = require_client_id(&headers)?;
    let note = exam_repo::update_question_note(
        &state.pool,
        &exam_id,
        &question_id,
        note_id,
        &client_id,
        &payload.content,
    )
    .await?;
    Ok(Json(note))
}

/// `DELETE /api/exams/{id}/questions/{question_id}/notes/{note_id}` — deletes a note owned by `X-Client-Id`.
async fn delete_question_note_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id, note_id)): Path<(String, String, i64)>,
) -> Result<Json<DeleteQuestionNoteResponse>, AppError> {
    let client_id = require_client_id(&headers)?;
    let res =
        exam_repo::delete_question_note(&state.pool, &exam_id, &question_id, note_id, &client_id)
            .await?;
    Ok(Json(res))
}

/// `PUT /api/exams/{id}/questions/{question_id}/notes/{note_id}/vote` — sets upvote/downvote/unvote.
async fn vote_question_note_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, question_id, note_id)): Path<(String, String, i64)>,
    Json(payload): Json<VoteNoteRequest>,
) -> Result<Json<VoteNoteResponse>, AppError> {
    let client_id = require_client_id(&headers)?;
    let res = exam_repo::vote_question_note(
        &state.pool,
        &exam_id,
        &question_id,
        note_id,
        &client_id,
        payload.vote,
    )
    .await?;
    Ok(Json(res))
}

/// `POST /api/clients/register` — registers a new unique client ID (generates one if taken).
async fn register_client_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ClientInfoResponse>, AppError> {
    let candidate = parse_optional_client_id(&headers)?;
    let info = exam_repo::register_unique_client(&state.pool, candidate.as_deref()).await?;
    Ok(Json(info))
}

/// `POST /api/clients/ensure` — ensures an existing client ID is recorded in PostgreSQL.
async fn ensure_client_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<ClientInfoResponse>, AppError> {
    let client_id = require_client_id(&headers)?;
    let info = exam_repo::ensure_client_id(&state.pool, &client_id).await?;
    Ok(Json(info))
}

/// `PUT /api/clients/id` — renames the client ID if the requested new ID is not taken.
async fn rename_client_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<RenameClientRequest>,
) -> Result<Json<ClientInfoResponse>, AppError> {
    let old_client_id = parse_optional_client_id(&headers)?;
    let new_client_id = validate_client_id(&payload.new_client_id)?;
    let info =
        exam_repo::rename_client_id(&state.pool, old_client_id.as_deref(), &new_client_id).await?;
    Ok(Json(info))
}

/// `POST /api/clients/sync` — verifies `targetClientId` exists, deletes current client data, and switches ID.
async fn sync_client_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<SyncClientRequest>,
) -> Result<Json<ClientInfoResponse>, AppError> {
    let current_client_id = parse_optional_client_id(&headers)?;
    let target_client_id = validate_client_id(&payload.target_client_id)?;
    let info =
        exam_repo::sync_client_id(&state.pool, current_client_id.as_deref(), &target_client_id)
            .await?;
    Ok(Json(info))
}

/// `GET /api/exams/{id}/mock-exams/{mock_exam_id}/report` — computes the score report for a mock exam.
async fn get_mock_exam_report_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((exam_id, mock_exam_id)): Path<(String, String)>,
) -> Result<Json<MockExamReport>, AppError> {
    let client_id = parse_optional_client_id(&headers)?;
    let report =
        exam_repo::get_mock_exam_report(&state.pool, &exam_id, &mock_exam_id, client_id.as_deref())
            .await?;
    Ok(Json(report))
}

/// Sub-router mounted under `/api`.
pub fn router() -> Router<AppState> {
    Router::new()
        .route("/exams", get(list_exams_handler))
        .route("/exams/{id}", get(get_exam_overview_handler))
        .route(
            "/exams/{id}/mock-exams/{mock_exam_id}/report",
            get(get_mock_exam_report_handler),
        )
        .route("/exams/{id}/questions", get(get_exam_question_handler))
        .route(
            "/exams/{id}/answers",
            post(submit_exam_answer_handler).delete(reset_exam_progress_handler),
        )
        .route(
            "/exams/{id}/answers/{question_id}",
            delete(reset_question_answer_handler),
        )
        .route("/exams/{id}/flags", put(flag_question_handler))
        .route(
            "/exams/{id}/flags/{question_id}",
            delete(unflag_question_handler),
        )
        .route(
            "/exams/{id}/questions/{question_id}/notes",
            get(list_question_notes_handler).post(create_question_note_handler),
        )
        .route(
            "/exams/{id}/questions/{question_id}/notes/{note_id}",
            put(update_question_note_handler).delete(delete_question_note_handler),
        )
        .route(
            "/exams/{id}/questions/{question_id}/notes/{note_id}/vote",
            put(vote_question_note_handler),
        )
        .route("/clients/register", post(register_client_handler))
        .route("/clients/ensure", post(ensure_client_handler))
        .route("/clients/id", put(rename_client_handler))
        .route("/clients/sync", post(sync_client_handler))
}
