use std::collections::{HashMap, HashSet};

use crate::{
    models::common::{PracticeScope, QuestionFilter, QuestionNavItem, QuestionNavStatus},
    repositories::{
        answer::ClientAnswerRow, mock_exam::MockQuestionOrderRow, question::QuestionMetaRow,
    },
};

pub(crate) fn filter_and_sort_scoped_questions<'a>(
    all_meta: &'a [QuestionMetaRow],
    scope: &PracticeScope,
    filter: QuestionFilter,
    mock_orders: Option<&[MockQuestionOrderRow]>,
    answer_by_qid: &HashMap<&str, &ClientAnswerRow>,
    flagged_set: &HashSet<&str>,
) -> Vec<&'a QuestionMetaRow> {
    let mock_order_map: HashMap<&str, i32> = mock_orders
        .map(|rows| {
            rows.iter()
                .map(|r| (r.question_id.as_str(), r.sort_order))
                .collect()
        })
        .unwrap_or_default();

    let mut scoped: Vec<&'a QuestionMetaRow> = all_meta
        .iter()
        .filter(|q| {
            scope.matches_meta(
                &q.topic_id,
                q.case_study_id.as_deref(),
                q.series_id.as_deref(),
                q.question_type,
                mock_order_map.contains_key(q.id.as_str()),
            )
        })
        .filter(|q| match filter {
            QuestionFilter::All => true,
            QuestionFilter::Wrong => answer_by_qid
                .get(q.id.as_str())
                .is_some_and(|a| !a.is_correct),
            QuestionFilter::Flagged => flagged_set.contains(q.id.as_str()),
        })
        .collect();

    if scope.mock_exam_id().is_some() {
        scoped.sort_by_key(|q| {
            (
                mock_order_map
                    .get(q.id.as_str())
                    .copied()
                    .unwrap_or(i32::MAX),
                q.question_index,
            )
        });
    }
    // Note: `all_meta` is already sorted by `question_index ASC` from SQL.
    scoped
}

pub(crate) fn select_question_position(
    scoped: &[&QuestionMetaRow],
    requested_q: Option<i32>,
    scope: &PracticeScope,
    filter: QuestionFilter,
    exam_last_index: Option<i32>,
) -> usize {
    if let Some(q_idx) = requested_q {
        return scoped
            .iter()
            .position(|q| q.question_index == q_idx)
            .unwrap_or(0);
    }

    if scope.is_all()
        && filter == QuestionFilter::All
        && let Some(last_idx) = exam_last_index
        && let Some(pos) = scoped.iter().position(|q| q.question_index == last_idx)
    {
        return pos;
    }

    0
}

pub(crate) fn build_nav_items(
    scoped: &[&QuestionMetaRow],
    answer_by_qid: &HashMap<&str, &ClientAnswerRow>,
    flagged_set: &HashSet<&str>,
) -> Vec<QuestionNavItem> {
    scoped
        .iter()
        .map(|q| {
            let status = match answer_by_qid.get(q.id.as_str()) {
                None => QuestionNavStatus::Unanswered,
                Some(a) if a.is_correct => QuestionNavStatus::Correct,
                Some(_) => QuestionNavStatus::Incorrect,
            };
            QuestionNavItem {
                index: q.question_index,
                status,
                is_flagged: flagged_set.contains(q.id.as_str()),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use sqlx::types::Json;

    use super::*;
    use crate::models::{answer::AnswerValue, common::QuestionType};

    fn meta(id: &str, idx: i32, topic: &str, qt: QuestionType) -> QuestionMetaRow {
        QuestionMetaRow {
            id: id.to_string(),
            topic_id: topic.to_string(),
            case_study_id: None,
            series_id: None,
            question_type: qt,
            question_index: idx,
        }
    }

    #[test]
    fn filters_by_series_scope() {
        let mut q1 = meta("q1", 1, "t1", QuestionType::SingleChoice);
        q1.series_id = Some("series-1".to_string());
        let mut q2 = meta("q2", 2, "t1", QuestionType::SingleChoice);
        q2.series_id = Some("series-2".to_string());
        let q3 = meta("q3", 3, "t1", QuestionType::SingleChoice);
        let all = vec![q1, q2, q3];

        let all_series = filter_and_sort_scoped_questions(
            &all,
            &PracticeScope::Series(None),
            QuestionFilter::All,
            None,
            &HashMap::new(),
            &HashSet::new(),
        );
        assert_eq!(
            all_series.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(),
            vec!["q1", "q2"]
        );

        let one_series = filter_and_sort_scoped_questions(
            &all,
            &PracticeScope::Series(Some("series-2".to_string())),
            QuestionFilter::All,
            None,
            &HashMap::new(),
            &HashSet::new(),
        );
        assert_eq!(
            one_series.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(),
            vec!["q2"]
        );
    }

    #[test]
    fn filters_by_scope_and_orders_mock_with_tie_breaker() {
        let all = vec![
            meta("q1", 1, "t1", QuestionType::SingleChoice),
            meta("q2", 2, "t2", QuestionType::MultipleChoice),
            meta("q3", 3, "t1", QuestionType::Hotspot),
        ];
        let mock_orders = vec![
            MockQuestionOrderRow {
                question_id: "q3".to_string(),
                sort_order: 1,
            },
            MockQuestionOrderRow {
                question_id: "q1".to_string(),
                sort_order: 1,
            },
        ];
        let scoped = filter_and_sort_scoped_questions(
            &all,
            &PracticeScope::Mock("m1".to_string()),
            QuestionFilter::All,
            Some(&mock_orders),
            &HashMap::new(),
            &HashSet::new(),
        );
        let ids: Vec<&str> = scoped.iter().map(|q| q.id.as_str()).collect();
        assert_eq!(ids, vec!["q1", "q3"]);
    }

    #[test]
    fn filters_wrong_and_flagged_and_builds_nav() {
        let all = vec![
            meta("q1", 1, "t1", QuestionType::SingleChoice),
            meta("q2", 2, "t1", QuestionType::SingleChoice),
        ];
        let ans1 = ClientAnswerRow {
            question_id: "q1".to_string(),
            submitted_answer: Json(AnswerValue::Choice(vec!["a".to_string()])),
            earned_points: 0,
            is_correct: false,
        };
        let mut answers = HashMap::new();
        answers.insert("q1", &ans1);
        let mut flagged = HashSet::new();
        flagged.insert("q2");

        let wrong = filter_and_sort_scoped_questions(
            &all,
            &PracticeScope::All,
            QuestionFilter::Wrong,
            None,
            &answers,
            &flagged,
        );
        assert_eq!(wrong.len(), 1);
        assert_eq!(wrong[0].id, "q1");

        let nav = build_nav_items(&[&all[0], &all[1]], &answers, &flagged);
        assert_eq!(nav[0].status, QuestionNavStatus::Incorrect);
        assert!(!nav[0].is_flagged);
        assert_eq!(nav[1].status, QuestionNavStatus::Unanswered);
        assert!(nav[1].is_flagged);
    }

    #[test]
    fn selects_requested_or_resume_position() {
        let q1 = meta("q1", 1, "t1", QuestionType::SingleChoice);
        let q2 = meta("q2", 5, "t1", QuestionType::SingleChoice);
        let scoped = vec![&q1, &q2];

        assert_eq!(
            select_question_position(
                &scoped,
                Some(5),
                &PracticeScope::All,
                QuestionFilter::All,
                None
            ),
            1
        );
        assert_eq!(
            select_question_position(
                &scoped,
                Some(999),
                &PracticeScope::All,
                QuestionFilter::All,
                None
            ),
            0
        );
        assert_eq!(
            select_question_position(
                &scoped,
                None,
                &PracticeScope::All,
                QuestionFilter::All,
                Some(5)
            ),
            1
        );
        assert_eq!(
            select_question_position(
                &scoped,
                None,
                &PracticeScope::Topic("t1".to_string()),
                QuestionFilter::All,
                Some(5),
            ),
            0
        );
    }
}
