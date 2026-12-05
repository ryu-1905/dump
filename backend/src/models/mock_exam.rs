use serde::Serialize;

use crate::models::common::{LocalizedText, QuestionNavStatus};

/// Per-topic breakdown item inside `MockExamReport`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MockExamTopicReport {
    pub id: String,
    pub name: LocalizedText,
    pub question_count: i64,
    pub correct_count: i64,
    pub earned_points: i64,
    pub max_points: i64,
    pub percentage: f64,
}

/// Per-question review row inside `MockExamReport`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MockExamQuestionReportItem {
    pub order: i32,
    pub question_id: String,
    pub question_index: i32,
    pub topic_id: String,
    pub topic_name: LocalizedText,
    pub status: QuestionNavStatus,
    pub earned_points: i16,
    pub max_points: i16,
    pub is_flagged: bool,
}

/// Score report returned by `GET /exam/{id}/mock/{mockExamId}/report`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MockExamReport {
    pub exam_id: String,
    pub exam_code: String,
    pub exam_title: String,
    pub mock_exam_id: String,
    pub title: LocalizedText,
    pub duration_minutes: i16,
    pub passing_score: i16,
    pub total_questions: i64,
    pub earned_points: i64,
    pub total_max_points: i64,
    pub percentage: f64,
    pub scaled_score: i32,
    pub passed: bool,
    pub points_needed_to_pass: i64,
    pub questions_needed_to_pass: i64,
    pub topics: Vec<MockExamTopicReport>,
    pub questions: Vec<MockExamQuestionReportItem>,
}
