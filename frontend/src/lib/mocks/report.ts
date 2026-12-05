import { createApiError } from '#lib/api/client';
import { MOCK_EXAMS } from '#lib/mocks/fixtures';
import {
	buildMockQuestions,
	buildMockTopics,
	buildSeededAnswers,
	sliceMockChunk
} from '#lib/mocks/generators';
import { mergeExamWithProgress, readProgressStore } from '#lib/mocks/store';
import type {
	MockExamQuestionReportItem,
	MockExamReport,
	MockExamTopicReport,
	QuestionNavStatus
} from '#lib/types/exam';

export const mockGetMockExamReport = (
	examId: string,
	mockExamId: string
): Promise<MockExamReport> => {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(createApiError(404, `Exam '${examId}' not found`));
	}

	const store = readProgressStore();
	const entry = store[examId];
	const summary = mergeExamWithProgress(baseExam, entry);
	const topics = buildMockTopics(summary);
	const allQuestions = buildMockQuestions(summary, topics);
	const answers = entry?.answers ?? buildSeededAnswers(baseExam, allQuestions);
	const flags = new Set(entry?.flags ?? []);

	const chunk = sliceMockChunk(allQuestions, mockExamId);
	if (chunk.length === 0) {
		return Promise.reject(createApiError(404, `Mock exam '${mockExamId}' not found`));
	}

	const match = /^mock-(\d+)$/.exec(mockExamId);
	const num = match ? Number(match[1]) : 1;
	const passingScore = 700;
	const durationMinutes = 100;
	const topicLookup = new Map(topics.map((t) => [t.id, t]));
	const topicMap = new Map<string, MockExamTopicReport>();

	let totalMaxPoints = 0;
	let earnedPoints = 0;
	const reportQuestions: MockExamQuestionReportItem[] = chunk.map((q, idx) => {
		const ans = answers[q.id];
		const status: QuestionNavStatus = ans
			? ans.isCorrect
				? 'correct'
				: 'incorrect'
			: 'unanswered';
		const rowEarned = ans ? Math.min(ans.earnedPoints, q.maxPoints) : 0;
		totalMaxPoints += q.maxPoints;
		earnedPoints += rowEarned;

		const topicMeta = topicLookup.get(q.topicId);
		const existingTopic = topicMap.get(q.topicId) ?? {
			id: q.topicId,
			name: topicMeta?.name ?? { en: q.topicId },
			questionCount: 0,
			correctCount: 0,
			earnedPoints: 0,
			maxPoints: 0,
			percentage: 0
		};
		topicMap.set(q.topicId, {
			...existingTopic,
			questionCount: existingTopic.questionCount + 1,
			correctCount: existingTopic.correctCount + (status === 'correct' ? 1 : 0),
			earnedPoints: existingTopic.earnedPoints + rowEarned,
			maxPoints: existingTopic.maxPoints + q.maxPoints
		});

		return {
			order: idx + 1,
			questionId: q.id,
			questionIndex: q.index,
			topicId: q.topicId,
			topicName: topicMeta?.name ?? { en: q.topicId },
			status,
			earnedPoints: rowEarned,
			maxPoints: q.maxPoints,
			isFlagged: flags.has(q.id)
		};
	});

	const ratio = totalMaxPoints > 0 ? earnedPoints / totalMaxPoints : 0;
	const percentage = Math.round(ratio * 1000) / 10;
	const scaledScore = totalMaxPoints > 0 ? Math.round(ratio * 1000) : 0;
	const passed = totalMaxPoints > 0 && scaledScore >= passingScore;

	let pointsNeededToPass = 0;
	let questionsNeededToPass = 0;
	if (!passed && totalMaxPoints > 0) {
		let minRequiredPoints = totalMaxPoints;
		for (let pts = 0; pts <= totalMaxPoints; pts += 1) {
			if (Math.round((pts / totalMaxPoints) * 1000) >= passingScore) {
				minRequiredPoints = pts;
				break;
			}
		}
		pointsNeededToPass = Math.max(0, minRequiredPoints - earnedPoints);
		const gains = reportQuestions
			.map((q) => Math.max(0, q.maxPoints - q.earnedPoints))
			.filter((g) => g > 0)
			.toSorted((a, b) => b - a);
		let cumulative = 0;
		for (const gain of gains) {
			if (cumulative >= pointsNeededToPass) break;
			cumulative += gain;
			questionsNeededToPass += 1;
		}
	}

	const topicReports: MockExamTopicReport[] = topics
		.map((t) => topicMap.get(t.id))
		.filter((t): t is MockExamTopicReport => Boolean(t))
		.map((t) => ({
			...t,
			percentage:
				t.maxPoints > 0
					? Math.round((t.earnedPoints / t.maxPoints) * 1000) / 10
					: t.questionCount > 0
						? Math.round((t.correctCount / t.questionCount) * 1000) / 10
						: 0
		}));

	return Promise.resolve({
		examId: summary.id,
		examCode: summary.code,
		examTitle: summary.title,
		mockExamId,
		title: {
			en: `${summary.code} Mock Exam ${num}`,
			vi: `Đề thi thử ${summary.code} số ${num}`
		},
		durationMinutes,
		passingScore,
		totalQuestions: chunk.length,
		earnedPoints,
		totalMaxPoints,
		percentage,
		scaledScore,
		passed,
		pointsNeededToPass,
		questionsNeededToPass,
		topics: topicReports,
		questions: reportQuestions
	});
};
