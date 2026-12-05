use serde::{Deserialize, Serialize};

/// Community note attached to a question (`question_notes`).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionNote {
    pub id: i64,
    pub question_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<i64>,
    pub client_id: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub is_owner: bool,
    pub upvotes: i64,
    pub downvotes: i64,
    pub score: i64,
    pub my_vote: i16,
    pub replies: Vec<QuestionNote>,
}

/// Response returned by `GET /exam/{id}/question/{question_id}/notes`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionNotesResponse {
    pub items: Vec<QuestionNote>,
    pub max_depth: u32,
}

/// Request body accepted by `POST /exam/{id}/question/{question_id}/notes`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuestionNoteRequest {
    pub content: String,
    #[serde(default)]
    pub parent_id: Option<i64>,
}

/// Request body accepted by `PATCH /exam/{id}/question/{question_id}/notes/{note_id}`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateQuestionNoteRequest {
    pub content: String,
}

/// Response returned by `DELETE /exam/{id}/question/{question_id}/notes/{note_id}`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteQuestionNoteResponse {
    pub id: i64,
    pub deleted: bool,
}

/// Request body accepted by `POST /exam/{id}/question/{question_id}/notes/{note_id}/vote`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteNoteRequest {
    pub vote: i16,
}

/// Response returned by `POST /exam/{id}/question/{question_id}/notes/{note_id}/vote`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VoteNoteResponse {
    pub note_id: i64,
    pub upvotes: i64,
    pub downvotes: i64,
    pub score: i64,
    pub my_vote: i16,
}
