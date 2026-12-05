import type { LocalizedText, QuestionNavStatus } from '#lib/types/question';

export interface ExamMockExamSummary {
	readonly id: string;
	readonly title: LocalizedText;
	readonly durationMinutes: number;
	readonly passingScore: number;
	readonly questionCount: number;
	readonly answeredCount?: number;
	readonly startQuestionIndex?: number;
	readonly continueQuestionIndex?: number | null;
}

export interface MockExamTopicReport {
	readonly id: string;
	readonly name: LocalizedText;
	readonly questionCount: number;
	readonly correctCount: number;
	readonly earnedPoints: number;
	readonly maxPoints: number;
	readonly percentage: number;
}

export interface MockExamQuestionReportItem {
	readonly order: number;
	readonly questionId: string;
	readonly questionIndex: number;
	readonly topicId: string;
	readonly topicName: LocalizedText;
	readonly status: QuestionNavStatus;
	readonly earnedPoints: number;
	readonly maxPoints: number;
	readonly isFlagged: boolean;
}

export interface MockExamReport {
	readonly examId: string;
	readonly examCode: string;
	readonly examTitle: string;
	readonly mockExamId: string;
	readonly title: LocalizedText;
	readonly durationMinutes: number;
	readonly passingScore: number;
	readonly totalQuestions: number;
	readonly earnedPoints: number;
	readonly totalMaxPoints: number;
	readonly percentage: number;
	readonly scaledScore: number;
	readonly passed: boolean;
	readonly pointsNeededToPass: number;
	readonly questionsNeededToPass: number;
	readonly topics: readonly MockExamTopicReport[];
	readonly questions: readonly MockExamQuestionReportItem[];
}
