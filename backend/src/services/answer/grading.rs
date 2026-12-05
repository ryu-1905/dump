use std::collections::{BTreeMap, HashMap, HashSet};

use serde::Deserialize;
use serde_json::Value;

use crate::{
    models::{
        answer::{AnswerValue, MappingPairsError},
        common::QuestionType,
        question::{ChoiceSpec, DragDropSpec, HotspotSpec},
    },
    services::answer::AnswerError,
};

fn parse_spec<'a, T: Deserialize<'a>>(
    question_id: &str,
    spec: &'a Value,
) -> Result<T, AnswerError> {
    T::deserialize(spec).map_err(|err| AnswerError::InvalidQuestionSpec {
        question_id: question_id.to_string(),
        reason: err.to_string(),
    })
}

fn partial_credit_points(matches: usize, max_points: i16, is_correct: bool) -> i16 {
    if is_correct {
        return max_points;
    }
    let cap = max_points.saturating_sub(1);
    i16::try_from(matches).unwrap_or(cap).min(cap)
}

fn grade_choice(
    question_id: &str,
    question_type: QuestionType,
    spec: &Value,
    answer_key: Option<&AnswerValue>,
    max_points: i16,
    submitted: &AnswerValue,
) -> Result<(AnswerValue, i16, bool), AnswerError> {
    let AnswerValue::Choice(raw_selected) = submitted else {
        return Err(AnswerError::InvalidAnswerFormat {
            question_id: question_id.to_string(),
            expected: "an array of selected option IDs",
        });
    };
    let Some(AnswerValue::Choice(expected)) = answer_key else {
        return Err(AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        });
    };
    if expected.is_empty() {
        return Err(AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        });
    }

    let choice_spec: ChoiceSpec = parse_spec(question_id, spec)?;
    let valid_ids: HashSet<&str> = choice_spec
        .options
        .iter()
        .map(|opt| opt.id.as_str())
        .collect();

    let mut seen = HashSet::with_capacity(raw_selected.len());
    let mut normalized = Vec::with_capacity(raw_selected.len());
    for raw in raw_selected {
        let id = raw.trim();
        if !valid_ids.contains(id) {
            return Err(AnswerError::InvalidOptionId {
                question_id: question_id.to_string(),
                option_id: id.to_string(),
            });
        }
        if !seen.insert(id.to_string()) {
            return Err(AnswerError::DuplicateOptionId {
                question_id: question_id.to_string(),
                option_id: id.to_string(),
            });
        }
        normalized.push(id.to_string());
    }

    let expected_set: HashSet<&str> = expected.iter().map(String::as_str).collect();

    if question_type == QuestionType::SingleChoice {
        if normalized.len() != 1 {
            return Err(AnswerError::SingleChoiceCountInvalid {
                actual: normalized.len(),
            });
        }
        let is_correct = expected_set.contains(normalized[0].as_str());
        let earned = if is_correct { max_points } else { 0 };
        return Ok((AnswerValue::Choice(normalized), earned, is_correct));
    }

    let required_count = choice_spec.required_count.unwrap_or(expected.len());
    if required_count != expected.len() {
        return Err(AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        });
    }
    if normalized.len() != required_count {
        return Err(AnswerError::MultipleChoiceCountInvalid {
            required_count,
            actual: normalized.len(),
        });
    }

    let selected_set: HashSet<&str> = normalized.iter().map(String::as_str).collect();
    let matches = selected_set.intersection(&expected_set).count();
    let is_correct = expected_set == selected_set;
    let earned = partial_credit_points(matches, max_points, is_correct);
    Ok((AnswerValue::Choice(normalized), earned, is_correct))
}

fn score_mapping_answer(
    expected: &BTreeMap<String, String>,
    normalized: &BTreeMap<String, String>,
    max_points: i16,
) -> (AnswerValue, i16, bool) {
    let matches = expected
        .iter()
        .filter(|(k, v)| normalized.get(*k) == Some(*v))
        .count();
    let is_correct = matches == expected.len() && normalized.len() == expected.len();
    let earned = partial_credit_points(matches, max_points, is_correct);
    let stored = normalized
        .iter()
        .map(|(k, v)| BTreeMap::from([(k.clone(), v.clone())]))
        .collect();
    (AnswerValue::Mapping(stored), earned, is_correct)
}

fn parse_submitted_mapping(
    question_id: &str,
    submitted: &AnswerValue,
    expected_desc: &'static str,
) -> Result<BTreeMap<String, String>, AnswerError> {
    submitted.mapping_pairs().map_err(|err| match err {
        MappingPairsError::DuplicateKey { key } => AnswerError::DuplicateMappingKey {
            question_id: question_id.to_string(),
            key,
        },
        MappingPairsError::NotMapping | MappingPairsError::InvalidEntryShape => {
            AnswerError::InvalidAnswerFormat {
                question_id: question_id.to_string(),
                expected: expected_desc,
            }
        }
    })
}

fn grade_hotspot(
    question_id: &str,
    spec: &Value,
    answer_key: Option<&AnswerValue>,
    max_points: i16,
    submitted: &AnswerValue,
) -> Result<(AnswerValue, i16, bool), AnswerError> {
    let raw_map = parse_submitted_mapping(
        question_id,
        submitted,
        "an array of { slotId: choiceId } objects",
    )?;
    let expected = answer_key
        .and_then(|k| k.mapping_pairs().ok())
        .ok_or_else(|| AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        })?;

    let hs_spec: HotspotSpec = parse_spec(question_id, spec)?;
    if expected.len() != hs_spec.slots.len() || hs_spec.slots.is_empty() {
        return Err(AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        });
    }

    let slot_choices: HashMap<&str, HashSet<&str>> = hs_spec
        .slots
        .iter()
        .map(|slot| {
            let choices = slot.choices.iter().map(|c| c.id.as_str()).collect();
            (slot.id.as_str(), choices)
        })
        .collect();

    let mut normalized = BTreeMap::new();
    for (slot_id, raw_choice_id) in raw_map {
        let choice_id = raw_choice_id.trim();
        let Some(allowed_choices) = slot_choices.get(slot_id.as_str()) else {
            return Err(AnswerError::InvalidSlotId {
                question_id: question_id.to_string(),
                slot_id,
            });
        };
        if !allowed_choices.contains(choice_id) {
            return Err(AnswerError::InvalidSlotChoiceId {
                slot_id,
                choice_id: choice_id.to_string(),
            });
        }
        normalized.insert(slot_id, choice_id.to_string());
    }

    if normalized.len() != hs_spec.slots.len() {
        return Err(AnswerError::IncompleteHotspot {
            expected_slots: hs_spec.slots.len(),
            actual: normalized.len(),
        });
    }

    Ok(score_mapping_answer(&expected, &normalized, max_points))
}

fn grade_drag_drop(
    question_id: &str,
    spec: &Value,
    answer_key: Option<&AnswerValue>,
    max_points: i16,
    submitted: &AnswerValue,
) -> Result<(AnswerValue, i16, bool), AnswerError> {
    let raw_map = parse_submitted_mapping(
        question_id,
        submitted,
        "an array of { targetId: poolId } objects",
    )?;
    let expected = answer_key
        .and_then(|k| k.mapping_pairs().ok())
        .ok_or_else(|| AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        })?;

    let dd_spec: DragDropSpec = parse_spec(question_id, spec)?;
    if expected.len() != dd_spec.targets.len() || dd_spec.targets.is_empty() {
        return Err(AnswerError::MissingOrInvalidAnswerKey {
            question_id: question_id.to_string(),
        });
    }

    let valid_targets: HashSet<&str> = dd_spec.targets.iter().map(|t| t.id.as_str()).collect();
    let valid_pool: HashSet<&str> = dd_spec.pool.iter().map(|p| p.id.as_str()).collect();

    let mut used_pool = HashSet::new();
    let mut normalized = BTreeMap::new();
    for (target_id, raw_pool_id) in raw_map {
        let pool_id = raw_pool_id.trim();
        if !valid_targets.contains(target_id.as_str()) {
            return Err(AnswerError::InvalidTargetId {
                question_id: question_id.to_string(),
                target_id,
            });
        }
        if !valid_pool.contains(pool_id) {
            return Err(AnswerError::InvalidPoolId {
                question_id: question_id.to_string(),
                pool_id: pool_id.to_string(),
            });
        }
        if !dd_spec.reusable && !used_pool.insert(pool_id.to_string()) {
            return Err(AnswerError::PoolItemNotReusable {
                question_id: question_id.to_string(),
                pool_id: pool_id.to_string(),
            });
        }
        normalized.insert(target_id, pool_id.to_string());
    }

    if normalized.len() != dd_spec.targets.len() {
        return Err(AnswerError::IncompleteDragDrop {
            expected_targets: dd_spec.targets.len(),
            actual: normalized.len(),
        });
    }

    Ok(score_mapping_answer(&expected, &normalized, max_points))
}

/// Validates and grades a submitted answer against `spec` and `answer_key` for all 5 question types.
pub(crate) fn grade_answer(
    question_id: &str,
    question_type: QuestionType,
    spec: &Value,
    answer_key: Option<&AnswerValue>,
    max_points: i16,
    submitted: &AnswerValue,
) -> Result<(AnswerValue, i16, bool), AnswerError> {
    match question_type {
        QuestionType::Simulation => Err(AnswerError::SimulationNotGradable {
            question_id: question_id.to_string(),
        }),
        QuestionType::SingleChoice | QuestionType::MultipleChoice => grade_choice(
            question_id,
            question_type,
            spec,
            answer_key,
            max_points,
            submitted,
        ),
        QuestionType::Hotspot => {
            grade_hotspot(question_id, spec, answer_key, max_points, submitted)
        }
        QuestionType::DragDrop => {
            grade_drag_drop(question_id, spec, answer_key, max_points, submitted)
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn grades_single_choice() {
        let spec = json!({
            "options": [
                { "id": "a", "label": "A", "text": { "en": "Opt A" } },
                { "id": "b", "label": "B", "text": { "en": "Opt B" } }
            ]
        });
        let key = AnswerValue::Choice(vec!["b".to_string()]);
        let (stored, earned, ok) = grade_answer(
            "q1",
            QuestionType::SingleChoice,
            &spec,
            Some(&key),
            1,
            &AnswerValue::Choice(vec![" b ".to_string()]),
        )
        .unwrap();
        assert_eq!(stored, AnswerValue::Choice(vec!["b".to_string()]));
        assert_eq!(earned, 1);
        assert!(ok);
    }

    #[test]
    fn rejects_duplicate_choice_ids() {
        let spec = json!({
            "options": [{ "id": "a" }, { "id": "b" }],
            "requiredCount": 2
        });
        let key = AnswerValue::Choice(vec!["a".to_string(), "b".to_string()]);
        let err = grade_answer(
            "q1",
            QuestionType::MultipleChoice,
            &spec,
            Some(&key),
            2,
            &AnswerValue::Choice(vec!["a".to_string(), "a".to_string()]),
        )
        .unwrap_err();
        assert!(matches!(err, AnswerError::DuplicateOptionId { .. }));
    }

    #[test]
    fn grades_multiple_choice_with_partial_credit_and_all_or_nothing_cap() {
        let spec = json!({
            "options": [{ "id": "a" }, { "id": "b" }, { "id": "c" }],
            "requiredCount": 2
        });
        let key = AnswerValue::Choice(vec!["a".to_string(), "b".to_string()]);
        let (_, earned, ok) = grade_answer(
            "q2",
            QuestionType::MultipleChoice,
            &spec,
            Some(&key),
            2,
            &AnswerValue::Choice(vec!["a".to_string(), "c".to_string()]),
        )
        .unwrap();
        assert_eq!(earned, 1);
        assert!(!ok);

        // When max_points == 1, a wrong answer cannot earn 100% (1 point).
        let (_, earned_cap, ok_cap) = grade_answer(
            "q2",
            QuestionType::MultipleChoice,
            &spec,
            Some(&key),
            1,
            &AnswerValue::Choice(vec!["a".to_string(), "c".to_string()]),
        )
        .unwrap();
        assert_eq!(earned_cap, 0);
        assert!(!ok_cap);
    }

    #[test]
    fn rejects_multiple_choice_wrong_selection_count() {
        let spec = json!({
            "options": [{ "id": "a" }, { "id": "b" }, { "id": "c" }],
            "requiredCount": 2
        });
        let key = AnswerValue::Choice(vec!["a".to_string(), "b".to_string()]);
        let err = grade_answer(
            "q2",
            QuestionType::MultipleChoice,
            &spec,
            Some(&key),
            2,
            &AnswerValue::Choice(vec!["a".to_string()]),
        )
        .unwrap_err();
        assert!(matches!(
            err,
            AnswerError::MultipleChoiceCountInvalid {
                required_count: 2,
                actual: 1
            }
        ));
    }

    #[test]
    fn hotspot_handles_empty_array_and_rejects_trimmed_duplicates() {
        let spec = json!({
            "slots": [
                { "id": "s1", "choices": [{ "id": "yes" }, { "id": "no" }] },
                { "id": "s2", "choices": [{ "id": "yes" }, { "id": "no" }] }
            ]
        });
        let key: AnswerValue =
            serde_json::from_value(json!([{ "s1": "yes" }, { "s2": "no" }])).unwrap();

        let empty_submitted: AnswerValue = serde_json::from_value(json!([])).unwrap();
        let err = grade_answer(
            "q3",
            QuestionType::Hotspot,
            &spec,
            Some(&key),
            2,
            &empty_submitted,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            AnswerError::IncompleteHotspot {
                expected_slots: 2,
                actual: 0
            }
        ));

        let dup_submitted: AnswerValue =
            serde_json::from_value(json!([{ "s1": "yes" }, { " s1 ": "no" }])).unwrap();
        let dup_err = grade_answer(
            "q3",
            QuestionType::Hotspot,
            &spec,
            Some(&key),
            2,
            &dup_submitted,
        )
        .unwrap_err();
        assert!(matches!(dup_err, AnswerError::DuplicateMappingKey { .. }));

        let bad_choice: AnswerValue =
            serde_json::from_value(json!([{ "s1": "maybe" }, { "s2": "no" }])).unwrap();
        assert!(matches!(
            grade_answer(
                "q3",
                QuestionType::Hotspot,
                &spec,
                Some(&key),
                2,
                &bad_choice
            ),
            Err(AnswerError::InvalidSlotChoiceId { .. })
        ));
    }

    #[test]
    fn grades_drag_drop_and_enforces_reusability() {
        let non_reusable_spec = json!({
            "reusable": false,
            "pool": [{ "id": "p1" }, { "id": "p2" }],
            "targets": [{ "id": "t1" }, { "id": "t2" }]
        });
        let reusable_spec = json!({
            "reusable": true,
            "pool": [{ "id": "p1" }, { "id": "p2" }],
            "targets": [{ "id": "t1" }, { "id": "t2" }]
        });
        let key: AnswerValue =
            serde_json::from_value(json!([{ "t1": "p1" }, { "t2": "p2" }])).unwrap();

        let reused: AnswerValue =
            serde_json::from_value(json!([{ "t1": "p1" }, { "t2": "p1" }])).unwrap();
        assert!(matches!(
            grade_answer(
                "q4",
                QuestionType::DragDrop,
                &non_reusable_spec,
                Some(&key),
                2,
                &reused
            ),
            Err(AnswerError::PoolItemNotReusable { .. })
        ));

        let (_, earned, ok) = grade_answer(
            "q4",
            QuestionType::DragDrop,
            &reusable_spec,
            Some(&key),
            2,
            &reused,
        )
        .unwrap();
        assert_eq!(earned, 1);
        assert!(!ok);
    }

    #[test]
    fn rejects_simulation_and_corrupt_answer_key() {
        let err = grade_answer(
            "q5",
            QuestionType::Simulation,
            &json!({}),
            None,
            0,
            &AnswerValue::Choice(vec![]),
        )
        .unwrap_err();
        assert!(matches!(err, AnswerError::SimulationNotGradable { .. }));

        let empty_key = AnswerValue::Choice(vec![]);
        let key_err = grade_answer(
            "q6",
            QuestionType::Hotspot,
            &json!({ "slots": [{ "id": "s1", "choices": [{ "id": "yes" }] }] }),
            Some(&empty_key),
            1,
            &AnswerValue::Mapping(vec![BTreeMap::from([(
                "s1".to_string(),
                "yes".to_string(),
            )])]),
        )
        .unwrap_err();
        assert!(matches!(
            key_err,
            AnswerError::MissingOrInvalidAnswerKey { .. }
        ));
    }
}
