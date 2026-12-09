import type { ExamMockExamSummary } from '#lib/types/mock-exam';
import type {
	CaseStudy,
	ExamAnswerRecord,
	ExamQuestion,
	LocalizedText,
	QuestionNavItem,
	QuestionSeries,
	QuestionType
} from '#lib/types/question';

export * from '#lib/types/client';
export * from '#lib/types/mock-exam';
export * from '#lib/types/note';
export * from '#lib/types/question';

export type ExamProgressStatus = 'not_started' | 'in_progress' | 'completed';

export interface ExamSummary {
	readonly id: string;
	readonly code: string;
	readonly title: string;
	readonly vendor: string;
	readonly totalQuestions: number;
	readonly answeredCount: number;
	readonly lastQuestionIndex: number | null;
	readonly updatedAt: string;
}

export interface ExamListParams {
	readonly page?: number;
	readonly limit?: number;
	readonly q?: string;
	readonly status?: 'all' | ExamProgressStatus;
}

export interface PaginatedExamsResponse {
	readonly items: readonly ExamSummary[];
	readonly total: number;
	readonly page: number;
	readonly limit: number;
	readonly totalPages: number;
}

export interface ExamTopic {
	readonly id: string;
	readonly name: LocalizedText;
	readonly questionCount: number;
	readonly answeredCount?: number;
	readonly startQuestionIndex?: number;
	readonly continueQuestionIndex?: number | null;
}

export interface ExamQuestionTypeSummary {
	readonly questionType: QuestionType;
	readonly questionCount: number;
	readonly answeredCount?: number;
	readonly startQuestionIndex?: number;
	readonly continueQuestionIndex?: number | null;
}

export interface ExamCaseStudySummary {
	readonly id: string;
	readonly title: LocalizedText;
	readonly questionCount: number;
	readonly answeredCount?: number;
	readonly startQuestionIndex?: number;
	readonly continueQuestionIndex?: number | null;
}

export interface ExamQuestionSeriesSummary {
	readonly id: string;
	readonly title: LocalizedText;
	readonly questionCount: number;
	readonly answeredCount?: number;
	readonly startQuestionIndex?: number;
	readonly continueQuestionIndex?: number | null;
}

export interface ExamDetail extends ExamSummary {
	readonly description: LocalizedText;
	readonly topics: readonly ExamTopic[];
	readonly questionTypes: readonly ExamQuestionTypeSummary[];
	readonly caseStudies: readonly ExamCaseStudySummary[];
	readonly questionSeries: readonly ExamQuestionSeriesSummary[];
	readonly mockExams: readonly ExamMockExamSummary[];
}

export interface ExamQuestionPayload {
	readonly exam: ExamDetail;
	readonly totalInScope: number;
	readonly currentIndex: number;
	readonly question: ExamQuestion;
	readonly caseStudy?: CaseStudy | null;
	readonly questionSeries?: QuestionSeries | null;
	readonly answer: ExamAnswerRecord | null;
	readonly isFlagged: boolean;
	readonly navItems: readonly QuestionNavItem[];
	readonly answeredCount: number;
	readonly flaggedCount: number;
}

export interface ResetExamResponse {
	readonly examId: string;
	readonly reset: boolean;
}

export const getExamStatus = (exam: ExamSummary): ExamProgressStatus => {
	if (exam.answeredCount <= 0) return 'not_started';
	if (exam.answeredCount >= exam.totalQuestions) return 'completed';
	return 'in_progress';
};
