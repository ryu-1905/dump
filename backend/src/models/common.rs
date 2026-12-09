use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Error returned when parsing the `filter` query parameter.
#[derive(Debug, Error)]
#[non_exhaustive]
#[error("invalid filter '{value}' (expected all, wrong, or flagged)")]
pub struct QuestionFilterError {
    pub value: String,
}

/// Filter for scoped practice questions (`GET /exam/{id}/questions?filter=...`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestionFilter {
    All,
    Wrong,
    Flagged,
}

impl QuestionFilter {
    /// Parses the optional `filter` query parameter.
    pub fn parse(raw: Option<&str>) -> Result<Self, QuestionFilterError> {
        match raw.map(str::trim).filter(|s| !s.is_empty()) {
            None | Some("all") => Ok(Self::All),
            Some("wrong") => Ok(Self::Wrong),
            Some("flagged") => Ok(Self::Flagged),
            Some(other) => Err(QuestionFilterError {
                value: other.to_string(),
            }),
        }
    }
}

/// Error returned when parsing a `question_type` value.
#[derive(Debug, Error)]
#[non_exhaustive]
#[error("invalid question type '{value}'")]
pub struct QuestionTypeError {
    pub value: String,
}

/// Native PostgreSQL `question_type` enum for the 5 Microsoft-exam question formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "question_type", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum QuestionType {
    SingleChoice,
    MultipleChoice,
    Hotspot,
    DragDrop,
    Simulation,
}

impl QuestionType {
    /// Parses an optional `question_type` query parameter.
    pub fn parse(raw: Option<&str>) -> Result<Option<Self>, QuestionTypeError> {
        match raw.map(str::trim).filter(|s| !s.is_empty()) {
            None => Ok(None),
            Some("single_choice") => Ok(Some(Self::SingleChoice)),
            Some("multiple_choice") => Ok(Some(Self::MultipleChoice)),
            Some("hotspot") => Ok(Some(Self::Hotspot)),
            Some("drag_drop") => Ok(Some(Self::DragDrop)),
            Some("simulation") => Ok(Some(Self::Simulation)),
            Some(other) => Err(QuestionTypeError {
                value: other.to_string(),
            }),
        }
    }

    pub fn is_gradable(self) -> bool {
        !matches!(self, Self::Simulation)
    }
}

/// Bilingual text wrapper serialized as `{ "en": ..., "vi"?: ... }`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalizedText<T = String> {
    pub en: T,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vi: Option<T>,
}

/// Errors returned when parsing `(mode, id)` practice scope parameters.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum PracticeScopeError {
    #[error("invalid practice mode '{value}'")]
    InvalidMode { value: String },

    #[error("query parameter 'id' is required for mode '{mode}'")]
    MissingScopeId { mode: &'static str },

    #[error("query parameter 'id' is not allowed for mode '{mode}'")]
    UnexpectedScopeId { mode: &'static str },

    #[error(transparent)]
    InvalidQuestionType(#[from] QuestionTypeError),
}

/// Mutually exclusive scope for practice questions and progress reset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PracticeScope {
    All,
    Topic(String),
    CaseStudy(Option<String>),
    Series(Option<String>),
    QuestionType(QuestionType),
    Mock(String),
}

impl PracticeScope {
    /// Parses optional `(mode, id)` query parameters into a single scope variant.
    pub fn parse(mode: Option<&str>, id: Option<&str>) -> Result<Self, PracticeScopeError> {
        let normalized_id = id.map(str::trim).filter(|s| !s.is_empty());

        match mode.map(str::trim).filter(|s| !s.is_empty()) {
            None | Some("all") => {
                if normalized_id.is_some() {
                    return Err(PracticeScopeError::UnexpectedScopeId { mode: "all" });
                }
                Ok(Self::All)
            }
            Some("topic") => normalized_id
                .map(|v| Self::Topic(v.to_string()))
                .ok_or(PracticeScopeError::MissingScopeId { mode: "topic" }),
            Some("case_study") => Ok(Self::CaseStudy(normalized_id.map(str::to_string))),
            Some("series") => Ok(Self::Series(normalized_id.map(str::to_string))),
            Some("question_type") => {
                let raw_qt = normalized_id.ok_or(PracticeScopeError::MissingScopeId {
                    mode: "question_type",
                })?;
                let qt = QuestionType::parse(Some(raw_qt))?.ok_or(
                    PracticeScopeError::MissingScopeId {
                        mode: "question_type",
                    },
                )?;
                Ok(Self::QuestionType(qt))
            }
            Some("mock") => normalized_id
                .map(|v| Self::Mock(v.to_string()))
                .ok_or(PracticeScopeError::MissingScopeId { mode: "mock" }),
            Some(other) => Err(PracticeScopeError::InvalidMode {
                value: other.to_string(),
            }),
        }
    }

    pub fn mock_exam_id(&self) -> Option<&str> {
        match self {
            Self::Mock(id) => Some(id.as_str()),
            _ => None,
        }
    }

    pub fn is_all(&self) -> bool {
        matches!(self, Self::All)
    }

    /// Evaluates whether a question with the given metadata belongs to this scope.
    pub fn matches_meta(
        &self,
        topic_id: &str,
        case_study_id: Option<&str>,
        series_id: Option<&str>,
        question_type: QuestionType,
        in_mock: bool,
    ) -> bool {
        match self {
            Self::All => true,
            Self::Topic(tid) => topic_id == tid,
            Self::CaseStudy(None) => case_study_id.is_some(),
            Self::CaseStudy(Some(cs_id)) => case_study_id == Some(cs_id.as_str()),
            Self::Series(None) => series_id.is_some(),
            Self::Series(Some(sid)) => series_id == Some(sid.as_str()),
            Self::QuestionType(qt) => question_type == *qt,
            Self::Mock(_) => in_mock,
        }
    }
}

/// Navigation status for a question slot in the practice navigator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionNavStatus {
    Unanswered,
    Correct,
    Incorrect,
}

/// Single navigator item in `ExamQuestionPayload`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionNavItem {
    pub index: i32,
    pub status: QuestionNavStatus,
    pub is_flagged: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_question_filter_and_type() {
        assert_eq!(QuestionFilter::parse(None).unwrap(), QuestionFilter::All);
        assert_eq!(
            QuestionFilter::parse(Some(" wrong ")).unwrap(),
            QuestionFilter::Wrong
        );
        assert!(QuestionFilter::parse(Some("bogus")).is_err());

        assert_eq!(QuestionType::parse(None).unwrap(), None);
        assert_eq!(
            QuestionType::parse(Some("drag_drop")).unwrap(),
            Some(QuestionType::DragDrop)
        );
        assert!(QuestionType::parse(Some("essay")).is_err());
    }

    #[test]
    fn parses_practice_scope_and_matches_meta() {
        assert_eq!(
            PracticeScope::parse(None, None).unwrap(),
            PracticeScope::All
        );
        assert!(matches!(
            PracticeScope::parse(Some("all"), Some("extra")),
            Err(PracticeScopeError::UnexpectedScopeId { mode: "all" })
        ));
        assert!(matches!(
            PracticeScope::parse(Some("topic"), None),
            Err(PracticeScopeError::MissingScopeId { mode: "topic" })
        ));
        assert_eq!(
            PracticeScope::parse(Some("case_study"), None).unwrap(),
            PracticeScope::CaseStudy(None)
        );
        assert_eq!(
            PracticeScope::parse(Some("series"), None).unwrap(),
            PracticeScope::Series(None)
        );
        let series_one = PracticeScope::parse(Some("series"), Some("series-1")).unwrap();
        assert_eq!(series_one, PracticeScope::Series(Some("series-1".to_string())));
        assert!(series_one.matches_meta("t1", None, Some("series-1"), QuestionType::SingleChoice, false));
        assert!(!series_one.matches_meta("t1", None, Some("series-2"), QuestionType::SingleChoice, false));
        assert!(PracticeScope::Series(None).matches_meta(
            "t1",
            None,
            Some("series-1"),
            QuestionType::SingleChoice,
            false
        ));
        assert!(!PracticeScope::Series(None).matches_meta(
            "t1",
            None,
            None,
            QuestionType::SingleChoice,
            false
        ));
        let mock = PracticeScope::parse(Some("mock"), Some("m1")).unwrap();
        assert_eq!(mock.mock_exam_id(), Some("m1"));
        assert!(mock.matches_meta("t1", None, None, QuestionType::SingleChoice, true));
        assert!(!mock.matches_meta("t1", None, None, QuestionType::SingleChoice, false));
    }
}
