use std::collections::{HashMap, HashSet};

use crate::{
    models::{
        common::{LocalizedText, QuestionNavStatus, QuestionType},
        mock_exam::{MockExamQuestionReportItem, MockExamReport, MockExamTopicReport},
    },
    repositories::{
        answer::ReportAnswerRow,
        exam::{ExamRow, TopicRow},
        mock_exam::{MockExamRow, ReportQuestionRow},
    },
};

pub(crate) struct JoinedReportQuestion<'a> {
    pub(crate) question_id: String,
    pub(crate) question_index: i32,
    pub(crate) question_type: QuestionType,
    pub(crate) max_points: i16,
    pub(crate) topic_id: String,
    pub(crate) topic_name: &'a LocalizedText,
    pub(crate) topic_sort_order: i32,
    pub(crate) earned_points: Option<i16>,
    pub(crate) is_correct: Option<bool>,
    pub(crate) is_flagged: bool,
}

fn round_one_decimal(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

/// Computes the minimum integer points needed in `[0..=total_max_points]` such that
/// `round(pts / total_max_points * 1000) >= passing_target` in O(1) arithmetic.
/// Returns `None` if `passing_target > 1000` (unreachable).
fn min_points_to_pass(total_max_points: i64, passing_target: i32) -> Option<i64> {
    if total_max_points <= 0 {
        return None;
    }
    if passing_target <= 0 {
        return Some(0);
    }
    if passing_target > 1000 {
        return None;
    }
    let threshold = f64::from(passing_target) - 0.5;
    let raw = ((threshold * (total_max_points as f64)) / 1000.0).ceil() as i64;
    let mut pts = raw.clamp(0, total_max_points);
    // Adjust +/- 1 for floating-point boundary precision.
    while pts > 0
        && (((pts - 1) as f64 / total_max_points as f64) * 1000.0).round() as i32 >= passing_target
    {
        pts -= 1;
    }
    while pts <= total_max_points
        && (((pts as f64 / total_max_points as f64) * 1000.0).round() as i32) < passing_target
    {
        pts += 1;
    }
    (pts <= total_max_points).then_some(pts)
}

pub(crate) fn join_report_questions<'a>(
    question_rows: Vec<ReportQuestionRow>,
    topic_by_id: &HashMap<&str, &'a TopicRow>,
    answer_by_qid: &HashMap<&str, &ReportAnswerRow>,
    flagged_set: &HashSet<&str>,
) -> Vec<JoinedReportQuestion<'a>> {
    question_rows
        .into_iter()
        .filter_map(|q| {
            let topic = topic_by_id.get(q.topic_id.as_str()).copied()?;
            let ans = answer_by_qid.get(q.id.as_str()).copied();
            let clamped_earned = ans.map(|a| a.earned_points.clamp(0, q.max_points));
            Some(JoinedReportQuestion {
                is_flagged: flagged_set.contains(q.id.as_str()),
                question_id: q.id,
                question_index: q.question_index,
                question_type: q.question_type,
                max_points: q.max_points,
                topic_id: q.topic_id,
                topic_name: &topic.name.0,
                topic_sort_order: topic.sort_order,
                earned_points: clamped_earned,
                is_correct: ans.map(|a| a.is_correct),
            })
        })
        .collect()
}

/// Computes score metrics, topic breakdown, and per-question review items for a mock exam.
/// `Simulation` questions are excluded from `total_questions` and topic `question_count`.
pub(crate) fn build_mock_exam_report(
    exam: ExamRow,
    mock_exam: MockExamRow,
    rows: Vec<JoinedReportQuestion<'_>>,
) -> MockExamReport {
    let total_questions = rows
        .iter()
        .filter(|r| r.question_type.is_gradable())
        .count() as i64;
    let total_max_points: i64 = rows.iter().map(|r| i64::from(r.max_points)).sum();
    let earned_points: i64 = rows
        .iter()
        .map(|r| i64::from(r.earned_points.unwrap_or(0)))
        .sum();

    let (percentage, scaled_score) = if total_max_points > 0 {
        let ratio = earned_points as f64 / total_max_points as f64;
        (
            round_one_decimal(ratio * 100.0),
            (ratio * 1000.0).round() as i32,
        )
    } else {
        (0.0, 0)
    };

    let passing_target = i32::from(mock_exam.passing_score);
    let passed = total_max_points > 0 && scaled_score >= passing_target;

    let (points_needed_to_pass, questions_needed_to_pass) = if passed || total_max_points <= 0 {
        (0, 0)
    } else if let Some(min_required_points) = min_points_to_pass(total_max_points, passing_target) {
        let points_needed = (min_required_points - earned_points).max(0);

        let mut remaining_gains: Vec<i64> = rows
            .iter()
            .map(|r| (i64::from(r.max_points) - i64::from(r.earned_points.unwrap_or(0))).max(0))
            .filter(|&gain| gain > 0)
            .collect();
        remaining_gains.sort_unstable_by(|a, b| b.cmp(a));

        let mut cumulative = 0_i64;
        let mut questions_needed = 0_i64;
        for gain in remaining_gains {
            if cumulative >= points_needed {
                break;
            }
            cumulative += gain;
            questions_needed += 1;
        }
        (points_needed, questions_needed)
    } else {
        (0, 0)
    };

    struct TopicAcc<'a> {
        sort_order: i32,
        id: String,
        name: &'a LocalizedText,
        question_count: i64,
        correct_count: i64,
        earned_points: i64,
        max_points: i64,
    }

    let mut topic_map: HashMap<String, TopicAcc<'_>> = HashMap::new();
    let mut questions = Vec::with_capacity(rows.len());

    for (idx, row) in rows.into_iter().enumerate() {
        let status = match row.is_correct {
            Some(true) => QuestionNavStatus::Correct,
            Some(false) => QuestionNavStatus::Incorrect,
            None => QuestionNavStatus::Unanswered,
        };
        let row_earned = row.earned_points.unwrap_or(0);

        let entry = topic_map
            .entry(row.topic_id.clone())
            .or_insert_with(|| TopicAcc {
                sort_order: row.topic_sort_order,
                id: row.topic_id.clone(),
                name: row.topic_name,
                question_count: 0,
                correct_count: 0,
                earned_points: 0,
                max_points: 0,
            });
        if row.question_type.is_gradable() {
            entry.question_count += 1;
            if matches!(status, QuestionNavStatus::Correct) {
                entry.correct_count += 1;
            }
        }
        entry.earned_points += i64::from(row_earned);
        entry.max_points += i64::from(row.max_points);

        questions.push(MockExamQuestionReportItem {
            order: (idx + 1) as i32,
            question_id: row.question_id,
            question_index: row.question_index,
            topic_id: row.topic_id,
            topic_name: row.topic_name.clone(),
            status,
            earned_points: row_earned,
            max_points: row.max_points,
            is_flagged: row.is_flagged,
        });
    }

    let mut topic_accs: Vec<TopicAcc<'_>> = topic_map.into_values().collect();
    topic_accs.sort_by(|a, b| {
        a.sort_order
            .cmp(&b.sort_order)
            .then_with(|| a.id.cmp(&b.id))
    });

    let topics = topic_accs
        .into_iter()
        .map(|acc| {
            let topic_pct = if acc.max_points > 0 {
                round_one_decimal((acc.earned_points as f64 / acc.max_points as f64) * 100.0)
            } else if acc.question_count > 0 {
                round_one_decimal((acc.correct_count as f64 / acc.question_count as f64) * 100.0)
            } else {
                0.0
            };
            MockExamTopicReport {
                id: acc.id,
                name: acc.name.clone(),
                question_count: acc.question_count,
                correct_count: acc.correct_count,
                earned_points: acc.earned_points,
                max_points: acc.max_points,
                percentage: topic_pct,
            }
        })
        .collect();

    MockExamReport {
        exam_id: exam.id,
        exam_code: exam.code,
        exam_title: exam.title,
        mock_exam_id: mock_exam.id,
        title: mock_exam.title.0,
        duration_minutes: mock_exam.duration_minutes,
        passing_score: mock_exam.passing_score,
        total_questions,
        earned_points,
        total_max_points,
        percentage,
        scaled_score,
        passed,
        points_needed_to_pass,
        questions_needed_to_pass,
        topics,
        questions,
    }
}

#[cfg(test)]
mod tests {
    use sqlx::types::Json;

    use super::*;

    fn loc(s: &str) -> LocalizedText {
        LocalizedText {
            en: s.to_string(),
            vi: None,
        }
    }

    #[test]
    fn computes_min_points_to_pass_in_o1() {
        assert_eq!(min_points_to_pass(10, 700), Some(7));
        assert_eq!(min_points_to_pass(3, 700), Some(3)); // 2/3 = 667 < 700, 3/3 = 1000
        assert_eq!(min_points_to_pass(50, 700), Some(35));
        assert_eq!(min_points_to_pass(10, 1100), None);
        assert_eq!(min_points_to_pass(0, 700), None);
    }

    #[test]
    fn builds_report_with_clamping_and_simulation_excluded() {
        let exam = ExamRow {
            id: "e1".to_string(),
            code: "MB-330".to_string(),
            title: "Supply Chain".to_string(),
            vendor: "Microsoft".to_string(),
            updated_at: "2026-12-05".to_string(),
            description: Json(loc("Desc")),
        };
        let mock = MockExamRow {
            id: "m1".to_string(),
            title: Json(loc("Mock 1")),
            duration_minutes: 60,
            passing_score: 700,
        };
        let t1 = loc("Topic 1");
        let rows = vec![
            JoinedReportQuestion {
                question_id: "q1".to_string(),
                question_index: 1,
                question_type: QuestionType::SingleChoice,
                max_points: 1,
                topic_id: "t1".to_string(),
                topic_name: &t1,
                topic_sort_order: 1,
                earned_points: Some(1),
                is_correct: Some(true),
                is_flagged: false,
            },
            JoinedReportQuestion {
                question_id: "q2".to_string(),
                question_index: 2,
                question_type: QuestionType::MultipleChoice,
                max_points: 2,
                topic_id: "t1".to_string(),
                topic_name: &t1,
                topic_sort_order: 1,
                earned_points: Some(0),
                is_correct: Some(false),
                is_flagged: true,
            },
            JoinedReportQuestion {
                question_id: "q3".to_string(),
                question_index: 3,
                question_type: QuestionType::Simulation,
                max_points: 0,
                topic_id: "t1".to_string(),
                topic_name: &t1,
                topic_sort_order: 1,
                earned_points: None,
                is_correct: None,
                is_flagged: false,
            },
        ];

        let report = build_mock_exam_report(exam, mock, rows);
        assert_eq!(report.total_questions, 2);
        assert_eq!(report.earned_points, 1);
        assert_eq!(report.total_max_points, 3);
        assert_eq!(report.scaled_score, 333);
        assert!(!report.passed);
        assert_eq!(report.points_needed_to_pass, 2); // need 3 pts total, currently 1 -> +2
        assert_eq!(report.questions_needed_to_pass, 1); // q2 gives +2
        assert_eq!(report.topics[0].question_count, 2);
    }
}
