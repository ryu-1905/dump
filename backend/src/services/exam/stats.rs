use std::collections::{HashMap, HashSet};

use crate::{
    models::{
        common::QuestionType,
        exam::{
            ExamCaseStudySummary, ExamDetail, ExamMockExamSummary, ExamQuestionSeriesSummary,
            ExamQuestionTypeSummary, ExamSummary, ExamTopic, PaginatedExamsResponse,
        },
    },
    repositories::{
        exam::{CaseStudySummaryRow, ExamRow, QuestionSeriesSummaryRow, TopicRow},
        mock_exam::{MockExamQuestionRow, MockExamRow},
        question::QuestionMetaRow,
    },
    services::exam::ExamError,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StatusFilter {
    All,
    NotStarted,
    InProgress,
    Completed,
}

impl StatusFilter {
    pub(crate) fn parse(raw: Option<&str>) -> Result<Self, ExamError> {
        match raw.map(str::trim).filter(|s| !s.is_empty()) {
            None | Some("all") => Ok(Self::All),
            Some("not_started") => Ok(Self::NotStarted),
            Some("in_progress") => Ok(Self::InProgress),
            Some("completed") => Ok(Self::Completed),
            Some(other) => Err(ExamError::InvalidStatusFilter {
                value: other.to_string(),
            }),
        }
    }

    pub(crate) fn matches(self, total_questions: i64, answered_count: i64) -> bool {
        match self {
            Self::All => true,
            Self::NotStarted => answered_count == 0,
            Self::InProgress => answered_count > 0 && answered_count < total_questions,
            Self::Completed => total_questions > 0 && answered_count >= total_questions,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct GroupProgress {
    question_count: i64,
    raw_question_count: i64,
    answered_count: i64,
    start_question_index: Option<i32>,
    continue_question_index: Option<i32>,
}

impl GroupProgress {
    fn record(
        &mut self,
        question_index: i32,
        is_answered: bool,
        is_gradable: bool,
        last_question_index: Option<i32>,
    ) {
        self.raw_question_count += 1;
        if is_gradable {
            self.question_count += 1;
            if is_answered {
                self.answered_count += 1;
            }
        }
        self.start_question_index = Some(
            self.start_question_index
                .map_or(question_index, |m| m.min(question_index)),
        );
        if last_question_index == Some(question_index) {
            self.continue_question_index = last_question_index;
        }
    }
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    if needle.is_ascii() && haystack.is_ascii() {
        return haystack
            .as_bytes()
            .windows(needle.len())
            .any(|w| w.eq_ignore_ascii_case(needle.as_bytes()));
    }
    haystack.to_lowercase().contains(&needle.to_lowercase())
}

pub(crate) fn filter_and_paginate_exams(
    summaries: Vec<ExamSummary>,
    search: Option<&str>,
    status: StatusFilter,
    page: i64,
    limit: i64,
) -> PaginatedExamsResponse {
    let filtered: Vec<ExamSummary> = summaries
        .into_iter()
        .filter(|exam| {
            if let Some(needle) = search {
                let matches_text = contains_ignore_ascii_case(&exam.code, needle)
                    || contains_ignore_ascii_case(&exam.title, needle)
                    || contains_ignore_ascii_case(&exam.vendor, needle);
                if !matches_text {
                    return false;
                }
            }
            status.matches(exam.total_questions, exam.answered_count)
        })
        .collect();

    let total = filtered.len() as i64;
    let total_pages = if total == 0 {
        1
    } else {
        (total + limit - 1) / limit
    };
    let safe_page = page.min(total_pages);
    let start = ((safe_page - 1) * limit) as usize;
    let items = filtered
        .into_iter()
        .skip(start)
        .take(limit as usize)
        .collect();

    PaginatedExamsResponse {
        items,
        total,
        page: safe_page,
        limit,
        total_pages,
    }
}

pub(crate) struct OverviewInputs<'a> {
    pub(crate) exam: ExamRow,
    pub(crate) last_question_id: Option<&'a str>,
    pub(crate) topic_rows: Vec<TopicRow>,
    pub(crate) case_study_rows: Vec<CaseStudySummaryRow>,
    pub(crate) question_series_rows: Vec<QuestionSeriesSummaryRow>,
    pub(crate) mock_exam_rows: Vec<MockExamRow>,
    pub(crate) mock_question_rows: &'a [MockExamQuestionRow],
    pub(crate) question_rows: &'a [QuestionMetaRow],
    pub(crate) answered_ids: &'a [String],
}

/// Assembles `ExamDetail` from pre-fetched rows in a single O(Q) pass over `question_rows`.
/// `Simulation` questions are excluded from `total_questions` and `question_count` denominators.
pub(crate) fn assemble_overview(inputs: OverviewInputs<'_>) -> ExamDetail {
    let OverviewInputs {
        exam,
        last_question_id,
        topic_rows,
        case_study_rows,
        question_series_rows,
        mock_exam_rows,
        mock_question_rows,
        question_rows,
        answered_ids,
    } = inputs;
    let answered_set: HashSet<&str> = answered_ids.iter().map(String::as_str).collect();
    let question_by_id: HashMap<&str, &QuestionMetaRow> =
        question_rows.iter().map(|q| (q.id.as_str(), q)).collect();

    let last_question_index = last_question_id
        .and_then(|qid| question_by_id.get(qid).copied())
        .map(|q| q.question_index);

    let mut total_questions = 0_i64;
    let mut answered_count = 0_i64;
    let mut topic_stats: HashMap<&str, GroupProgress> = HashMap::with_capacity(topic_rows.len());
    let mut type_stats: HashMap<usize, GroupProgress> = HashMap::with_capacity(5);
    let mut cs_stats: HashMap<&str, GroupProgress> = HashMap::with_capacity(case_study_rows.len());
    let mut series_stats: HashMap<&str, GroupProgress> =
        HashMap::with_capacity(question_series_rows.len());

    let type_slot = |qt: QuestionType| match qt {
        QuestionType::SingleChoice => 0,
        QuestionType::MultipleChoice => 1,
        QuestionType::Hotspot => 2,
        QuestionType::DragDrop => 3,
        QuestionType::Simulation => 4,
    };

    for q in question_rows {
        let is_gradable = q.question_type.is_gradable();
        let is_answered = answered_set.contains(q.id.as_str());
        if is_gradable {
            total_questions += 1;
            if is_answered {
                answered_count += 1;
            }
        }

        topic_stats.entry(q.topic_id.as_str()).or_default().record(
            q.question_index,
            is_answered,
            is_gradable,
            last_question_index,
        );

        type_stats
            .entry(type_slot(q.question_type))
            .or_default()
            .record(
                q.question_index,
                is_answered,
                is_gradable,
                last_question_index,
            );

        if let Some(cs_id) = q.case_study_id.as_deref() {
            cs_stats.entry(cs_id).or_default().record(
                q.question_index,
                is_answered,
                is_gradable,
                last_question_index,
            );
        }

        if let Some(series_id) = q.series_id.as_deref() {
            series_stats.entry(series_id).or_default().record(
                q.question_index,
                is_answered,
                is_gradable,
                last_question_index,
            );
        }
    }

    let topics = topic_rows
        .into_iter()
        .map(|topic| {
            let stats = topic_stats
                .get(topic.id.as_str())
                .copied()
                .unwrap_or_default();
            ExamTopic {
                id: topic.id,
                name: topic.name.0,
                question_count: stats.question_count,
                answered_count: Some(stats.answered_count),
                start_question_index: stats.start_question_index,
                continue_question_index: stats.continue_question_index,
            }
        })
        .collect();

    const TYPE_ORDER: [QuestionType; 5] = [
        QuestionType::SingleChoice,
        QuestionType::MultipleChoice,
        QuestionType::Hotspot,
        QuestionType::DragDrop,
        QuestionType::Simulation,
    ];
    let question_types = TYPE_ORDER
        .into_iter()
        .enumerate()
        .filter_map(|(slot, qt)| {
            let stats = type_stats.get(&slot).copied()?;
            // Preserve Simulation entry if questions exist so users can still browse Simulation questions.
            stats.start_question_index?;
            let question_count = if qt.is_gradable() {
                stats.question_count
            } else {
                stats.raw_question_count
            };
            Some(ExamQuestionTypeSummary {
                question_type: qt,
                question_count,
                answered_count: Some(stats.answered_count),
                start_question_index: stats.start_question_index,
                continue_question_index: stats.continue_question_index,
            })
        })
        .collect();

    let mut case_studies: Vec<ExamCaseStudySummary> = case_study_rows
        .into_iter()
        .filter_map(|cs| {
            let stats = cs_stats.get(cs.id.as_str()).copied()?;
            stats.start_question_index?;
            Some(ExamCaseStudySummary {
                id: cs.id,
                title: cs.title.0,
                question_count: stats.question_count,
                answered_count: Some(stats.answered_count),
                start_question_index: stats.start_question_index,
                continue_question_index: stats.continue_question_index,
            })
        })
        .collect();
    case_studies.sort_by(|a, b| {
        a.start_question_index
            .cmp(&b.start_question_index)
            .then_with(|| a.id.cmp(&b.id))
    });

    let question_series: Vec<ExamQuestionSeriesSummary> = question_series_rows
        .into_iter()
        .filter_map(|series| {
            let stats = series_stats.get(series.id.as_str()).copied()?;
            stats.start_question_index?;
            Some(ExamQuestionSeriesSummary {
                id: series.id,
                title: series.title.0,
                question_count: stats.question_count,
                answered_count: Some(stats.answered_count),
                start_question_index: stats.start_question_index,
                continue_question_index: stats.continue_question_index,
            })
        })
        .collect();

    let mut mock_question_map: HashMap<&str, Vec<&QuestionMetaRow>> =
        HashMap::with_capacity(mock_exam_rows.len());
    for link in mock_question_rows {
        if let Some(q) = question_by_id.get(link.question_id.as_str()).copied() {
            mock_question_map
                .entry(link.mock_exam_id.as_str())
                .or_default()
                .push(q);
        }
    }

    let mock_exams = mock_exam_rows
        .into_iter()
        .filter_map(|me| {
            let linked = mock_question_map.get(me.id.as_str())?;
            if linked.is_empty() {
                return None;
            }
            let mut q_count = 0_i64;
            let mut a_count = 0_i64;
            let mut cont_idx: Option<i32> = None;
            for q in linked {
                if q.question_type.is_gradable() {
                    q_count += 1;
                    if answered_set.contains(q.id.as_str()) {
                        a_count += 1;
                    }
                }
                if last_question_index == Some(q.question_index) {
                    cont_idx = last_question_index;
                }
            }
            Some(ExamMockExamSummary {
                id: me.id,
                title: me.title.0,
                duration_minutes: me.duration_minutes,
                passing_score: me.passing_score,
                question_count: q_count,
                answered_count: Some(a_count),
                start_question_index: linked.first().map(|q| q.question_index),
                continue_question_index: cont_idx,
            })
        })
        .collect();

    ExamDetail {
        summary: ExamSummary {
            id: exam.id,
            code: exam.code,
            title: exam.title,
            vendor: exam.vendor,
            total_questions,
            answered_count,
            last_question_index,
            updated_at: exam.updated_at,
        },
        description: exam.description.0,
        topics,
        question_types,
        case_studies,
        question_series,
        mock_exams,
    }
}

#[cfg(test)]
mod tests {
    use sqlx::types::Json;

    use super::*;
    use crate::models::common::LocalizedText;

    fn loc(s: &str) -> Json<LocalizedText> {
        Json(LocalizedText {
            en: s.to_string(),
            vi: None,
        })
    }

    #[test]
    fn status_filter_parses_and_matches() {
        assert_eq!(StatusFilter::parse(None).unwrap(), StatusFilter::All);
        assert_eq!(
            StatusFilter::parse(Some(" completed ")).unwrap(),
            StatusFilter::Completed
        );
        assert!(StatusFilter::parse(Some("invalid")).is_err());

        assert!(StatusFilter::NotStarted.matches(10, 0));
        assert!(!StatusFilter::Completed.matches(0, 0));
        assert!(StatusFilter::InProgress.matches(10, 5));
        assert!(StatusFilter::Completed.matches(10, 10));
    }

    #[test]
    fn filters_and_paginates_exams() {
        let items = vec![
            ExamSummary {
                id: "mb330".to_string(),
                code: "MB-330".to_string(),
                title: "Supply Chain".to_string(),
                vendor: "Microsoft".to_string(),
                total_questions: 10,
                answered_count: 10,
                last_question_index: Some(10),
                updated_at: "2026-12-01".to_string(),
            },
            ExamSummary {
                id: "az104".to_string(),
                code: "AZ-104".to_string(),
                title: "Azure Admin".to_string(),
                vendor: "Microsoft".to_string(),
                total_questions: 20,
                answered_count: 0,
                last_question_index: None,
                updated_at: "2026-12-02".to_string(),
            },
        ];

        let res = filter_and_paginate_exams(
            items.clone(),
            Some("supply"),
            StatusFilter::Completed,
            1,
            10,
        );
        assert_eq!(res.total, 1);
        assert_eq!(res.items[0].id, "mb330");

        let empty = filter_and_paginate_exams(items, Some("nope"), StatusFilter::All, 5, 10);
        assert_eq!(empty.total, 0);
        assert_eq!(empty.total_pages, 1);
        assert_eq!(empty.page, 1);
    }

    #[test]
    fn assemble_overview_excludes_simulation_from_totals() {
        let exam = ExamRow {
            id: "e1".to_string(),
            code: "EX-1".to_string(),
            title: "Exam 1".to_string(),
            vendor: "MS".to_string(),
            updated_at: "2026-12-05".to_string(),
            description: loc("Desc"),
        };
        let topics = vec![TopicRow {
            id: "t1".to_string(),
            name: loc("Topic 1"),
            sort_order: 1,
        }];
        let questions = vec![
            QuestionMetaRow {
                id: "q1".to_string(),
                topic_id: "t1".to_string(),
                case_study_id: None,
                series_id: None,
                question_type: QuestionType::SingleChoice,
                question_index: 1,
            },
            QuestionMetaRow {
                id: "q2".to_string(),
                topic_id: "t1".to_string(),
                case_study_id: None,
                series_id: None,
                question_type: QuestionType::Simulation,
                question_index: 2,
            },
        ];
        let detail = assemble_overview(OverviewInputs {
            exam,
            last_question_id: Some("q1"),
            topic_rows: topics,
            case_study_rows: vec![],
            question_series_rows: vec![],
            mock_exam_rows: vec![],
            mock_question_rows: &[],
            question_rows: &questions,
            answered_ids: &["q1".to_string()],
        });
        assert_eq!(detail.summary.total_questions, 1);
        assert_eq!(detail.summary.answered_count, 1);
        assert_eq!(detail.summary.last_question_index, Some(1));
        assert_eq!(detail.topics[0].question_count, 1);
        assert_eq!(detail.topics[0].answered_count, Some(1));
        // Completed status is now reachable!
        assert!(StatusFilter::Completed.matches(
            detail.summary.total_questions,
            detail.summary.answered_count
        ));
        // Simulation type breakdown still reports its browseable raw question count.
        let sim_summary = detail
            .question_types
            .iter()
            .find(|qt| qt.question_type == QuestionType::Simulation)
            .expect("simulation breakdown row should exist");
        assert_eq!(sim_summary.question_count, 1);
    }

    #[test]
    fn switching_last_question_clears_previous_continue_indexes() {
        let exam = ExamRow {
            id: "e1".to_string(),
            code: "EX-1".to_string(),
            title: "Exam 1".to_string(),
            vendor: "MS".to_string(),
            updated_at: "2026-12-05".to_string(),
            description: loc("Desc"),
        };
        let topics = vec![
            TopicRow {
                id: "t1".to_string(),
                name: loc("Topic 1"),
                sort_order: 1,
            },
            TopicRow {
                id: "t2".to_string(),
                name: loc("Topic 2"),
                sort_order: 2,
            },
        ];
        let questions = vec![
            QuestionMetaRow {
                id: "q1".to_string(),
                topic_id: "t1".to_string(),
                case_study_id: None,
                series_id: Some("s1".to_string()),
                question_type: QuestionType::SingleChoice,
                question_index: 1,
            },
            QuestionMetaRow {
                id: "q2".to_string(),
                topic_id: "t2".to_string(),
                case_study_id: None,
                series_id: Some("s1".to_string()),
                question_type: QuestionType::Hotspot,
                question_index: 2,
            },
        ];
        let detail = assemble_overview(OverviewInputs {
            exam,
            last_question_id: Some("q2"),
            topic_rows: topics,
            case_study_rows: vec![],
            question_series_rows: vec![QuestionSeriesSummaryRow {
                id: "s1".to_string(),
                title: loc("Series 1"),
            }],
            mock_exam_rows: vec![],
            mock_question_rows: &[],
            question_rows: &questions,
            answered_ids: &["q1".to_string()],
        });
        assert_eq!(detail.topics[0].continue_question_index, None);
        assert_eq!(detail.topics[1].continue_question_index, Some(2));
        assert_eq!(detail.question_types[0].continue_question_index, None);
        assert_eq!(detail.question_types[1].continue_question_index, Some(2));
        assert_eq!(detail.question_series.len(), 1);
        assert_eq!(detail.question_series[0].question_count, 2);
        assert_eq!(detail.question_series[0].answered_count, Some(1));
        assert_eq!(detail.question_series[0].start_question_index, Some(1));
        assert_eq!(detail.question_series[0].continue_question_index, Some(2));
    }

    #[test]
    fn contains_ignore_ascii_case_handles_empty_and_unicode() {
        assert!(contains_ignore_ascii_case("MB-330", ""));
        assert!(contains_ignore_ascii_case("MB-330", "mb"));
        assert!(contains_ignore_ascii_case("Quản lý kho", "KHO"));
        assert!(!contains_ignore_ascii_case("MB-330", "AZ-104"));
    }
}
