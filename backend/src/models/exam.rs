use serde::{Deserialize, Serialize};

use crate::models::common::{LocalizedText, QuestionType};

/// Raw query parameters accepted by `GET /exams`.
#[derive(Debug, Deserialize)]
pub struct ExamListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub q: Option<String>,
    pub status: Option<String>,
}

/// Summary of an exam with client progress, returned in `GET /exams`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamSummary {
    pub id: String,
    pub code: String,
    pub title: String,
    pub vendor: String,
    pub total_questions: i64,
    pub answered_count: i64,
    pub last_question_index: Option<i32>,
    pub updated_at: String,
}

/// Paginated response envelope for `GET /exams`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedExamsResponse {
    pub items: Vec<ExamSummary>,
    pub total: i64,
    pub page: i64,
    pub limit: i64,
    pub total_pages: i64,
}

/// Topic metadata and per-topic progress inside `ExamDetail`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamTopic {
    pub id: String,
    pub name: LocalizedText,
    pub question_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_question_index: Option<i32>,
    pub continue_question_index: Option<i32>,
}

/// Question-type breakdown and progress inside `ExamDetail`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamQuestionTypeSummary {
    pub question_type: QuestionType,
    pub question_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_question_index: Option<i32>,
    pub continue_question_index: Option<i32>,
}

/// Case-study breakdown and progress inside `ExamDetail`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamCaseStudySummary {
    pub id: String,
    pub title: LocalizedText,
    pub question_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_question_index: Option<i32>,
    pub continue_question_index: Option<i32>,
}

/// Repeated-scenario Yes/No series breakdown and progress inside `ExamDetail`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamQuestionSeriesSummary {
    pub id: String,
    pub title: LocalizedText,
    pub question_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_question_index: Option<i32>,
    pub continue_question_index: Option<i32>,
}

/// Mock-exam breakdown and progress inside `ExamDetail`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamMockExamSummary {
    pub id: String,
    pub title: LocalizedText,
    pub duration_minutes: i16,
    pub passing_score: i16,
    pub question_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answered_count: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_question_index: Option<i32>,
    pub continue_question_index: Option<i32>,
}

/// Full exam overview returned by `GET /exam/{id}`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamDetail {
    #[serde(flatten)]
    pub summary: ExamSummary,
    pub description: LocalizedText,
    pub topics: Vec<ExamTopic>,
    pub question_types: Vec<ExamQuestionTypeSummary>,
    pub case_studies: Vec<ExamCaseStudySummary>,
    pub question_series: Vec<ExamQuestionSeriesSummary>,
    pub mock_exams: Vec<ExamMockExamSummary>,
}

/// Optional scope query parameters accepted by `DELETE /exam/{id}/answers`.
#[derive(Debug, Deserialize)]
pub struct ResetExamQuery {
    pub mode: Option<String>,
    pub id: Option<String>,
}

/// Response returned by `DELETE /exam/{id}/answers`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetExamResponse {
    pub exam_id: String,
    pub reset: bool,
}
