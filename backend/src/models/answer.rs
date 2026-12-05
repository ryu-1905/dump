use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Errors returned when flattening a mapping-based `AnswerValue`.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum MappingPairsError {
    #[error("expected an array of {{ key: value }} objects")]
    NotMapping,

    #[error("each mapping entry must contain exactly one key")]
    InvalidEntryShape,

    #[error("duplicate mapping key '{key}'")]
    DuplicateKey { key: String },
}

/// Polymorphic answer value stored in `questions.answer_key` and `client_answers.submitted_answer`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AnswerValue {
    Choice(Vec<String>),
    Mapping(Vec<BTreeMap<String, String>>),
}

impl AnswerValue {
    /// Flattens an array of single-key mapping objects `[{"s1": "c1"}, ...]` into a `BTreeMap`.
    /// Empty `Choice([])` is treated as an empty mapping because `#[serde(untagged)]` decodes `[]` as `Choice([])`.
    pub fn mapping_pairs(&self) -> Result<BTreeMap<String, String>, MappingPairsError> {
        let items = match self {
            Self::Mapping(items) => items,
            Self::Choice(items) if items.is_empty() => return Ok(BTreeMap::new()),
            Self::Choice(_) => return Err(MappingPairsError::NotMapping),
        };

        let mut pairs = BTreeMap::new();
        for entry in items {
            if entry.len() != 1 {
                return Err(MappingPairsError::InvalidEntryShape);
            }
            let (raw_key, val) = entry
                .iter()
                .next()
                .ok_or(MappingPairsError::InvalidEntryShape)?;
            let key = raw_key.trim().to_string();
            if pairs.insert(key.clone(), val.clone()).is_some() {
                return Err(MappingPairsError::DuplicateKey { key });
            }
        }
        Ok(pairs)
    }
}

/// Request body accepted by `POST /exam/{id}/question/{question_id}/answer`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubmitAnswerRequest {
    pub submitted_answer: AnswerValue,
}

/// Response returned by `DELETE /exam/{id}/question/{question_id}/answer`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetQuestionResponse {
    pub question_id: String,
    pub reset: bool,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn treats_empty_json_array_as_empty_mapping() {
        let val: AnswerValue = serde_json::from_value(json!([])).unwrap();
        assert!(val.mapping_pairs().unwrap().is_empty());
    }

    #[test]
    fn rejects_duplicate_keys_after_trimming() {
        let val: AnswerValue =
            serde_json::from_value(json!([{ "s1": "c1" }, { " s1 ": "c2" }])).unwrap();
        assert_eq!(
            val.mapping_pairs(),
            Err(MappingPairsError::DuplicateKey {
                key: "s1".to_string()
            })
        );
    }

    #[test]
    fn rejects_non_empty_choice_as_mapping() {
        let val = AnswerValue::Choice(vec!["a".to_string()]);
        assert_eq!(val.mapping_pairs(), Err(MappingPairsError::NotMapping));
    }
}
