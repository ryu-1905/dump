use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{
    answer::AnswerValue,
    common::{LocalizedText, QuestionNavItem, QuestionType},
    exam::ExamDetail,
};

/// Query parameters accepted by `GET /exam/{id}/questions`.
#[derive(Debug, Deserialize)]
pub struct ExamQuestionQuery {
    pub q: Option<i32>,
    pub mode: Option<String>,
    pub id: Option<String>,
    pub filter: Option<String>,
}

/// Single option inside a `single_choice` / `multiple_choice` `spec.options` array.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionOption {
    pub id: String,
}

/// Typed `spec` for `single_choice` and `multiple_choice` questions.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceSpec {
    pub options: Vec<QuestionOption>,
    #[serde(default)]
    pub required_count: Option<usize>,
}

/// Single choice inside a `hotspot` slot.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotSlotChoice {
    pub id: String,
}

/// Single dropdown or Yes/No row inside a `hotspot` `spec.slots` array.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotSlot {
    pub id: String,
    pub choices: Vec<HotspotSlotChoice>,
}

/// Typed `spec` for `hotspot` questions.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotSpec {
    pub slots: Vec<HotspotSlot>,
}

/// Draggable item inside `drag_drop` `spec.pool`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DragDropItem {
    pub id: String,
}

/// Drop target slot inside `drag_drop` `spec.targets`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DragDropTarget {
    pub id: String,
}

/// Typed `spec` for `drag_drop` questions.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DragDropSpec {
    #[serde(default)]
    pub reusable: bool,
    pub pool: Vec<DragDropItem>,
    pub targets: Vec<DragDropTarget>,
}

/// Single section tab inside a Microsoft-style `CaseStudy`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseStudySection {
    pub id: String,
    pub title: LocalizedText,
    pub content: LocalizedText,
}

/// Shared scenario context attached to case-study questions.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseStudy {
    pub id: String,
    pub title: LocalizedText,
    pub sections: Vec<CaseStudySection>,
}

/// Shared scenario context attached to Yes/No repeated-scenario series questions.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionSeries {
    pub id: String,
    pub title: LocalizedText,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scenario: Option<LocalizedText>,
}

/// Full question payload returned inside `ExamQuestionPayload`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamQuestion {
    pub id: String,
    pub topic_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_study_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series_id: Option<String>,
    pub index: i32,
    pub question_type: QuestionType,
    pub prompt: LocalizedText,
    pub spec: Value,
    pub answer_key: Option<AnswerValue>,
    pub max_points: i16,
    pub explanation: LocalizedText,
    pub keywords: LocalizedText<Vec<String>>,
}

/// Client's submitted answer record for a single question.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamAnswerRecord {
    pub question_id: String,
    pub submitted_answer: AnswerValue,
    pub earned_points: i16,
    pub max_points: i16,
    pub is_correct: bool,
}

/// Response payload for `GET /exam/{id}/questions`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamQuestionPayload {
    pub exam: ExamDetail,
    pub total_in_scope: i64,
    pub current_index: i32,
    pub question: ExamQuestion,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub case_study: Option<CaseStudy>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question_series: Option<QuestionSeries>,
    pub answer: Option<ExamAnswerRecord>,
    pub is_flagged: bool,
    pub nav_items: Vec<QuestionNavItem>,
    pub answered_count: i64,
    pub flagged_count: i64,
}

/// Response returned by `PUT` and `DELETE /exam/{id}/question/{question_id}/flag`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlagQuestionResponse {
    pub question_id: String,
    pub is_flagged: bool,
}
