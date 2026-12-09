export type QuestionType =
	'single_choice' | 'multiple_choice' | 'hotspot' | 'drag_drop' | 'simulation';

export type QuestionFilter = 'all' | 'wrong' | 'flagged';

export type PracticeMode = 'all' | 'topic' | 'case_study' | 'series' | 'question_type' | 'mock';

export interface PracticeScopeParams {
	readonly mode?: PracticeMode | null;
	readonly id?: string | null;
}

export interface ScopeBadgeItem {
	readonly label: string;
	readonly muted?: boolean;
}

export interface LocalizedText<T = string> {
	readonly en: T;
	readonly vi?: T;
}

export type AnswerValue = string[] | Record<string, string>[];

export interface QuestionOption {
	readonly id: string;
	readonly label: string;
	readonly text: LocalizedText;
}

export interface ChoiceSpec {
	readonly options: readonly QuestionOption[];
	readonly requiredCount?: number;
}

export interface HotspotSlotChoice {
	readonly id: string;
	readonly text: LocalizedText;
}

export interface HotspotSlot {
	readonly id: string;
	readonly label: LocalizedText;
	readonly choices: readonly HotspotSlotChoice[];
}

export interface HotspotSpec {
	readonly mode: 'dropdown' | 'yes_no';
	readonly slots: readonly HotspotSlot[];
}

export interface DragDropItem {
	readonly id: string;
	readonly text: LocalizedText;
}

export interface DragDropTarget {
	readonly id: string;
	readonly label: LocalizedText;
}

export interface DragDropSpec {
	readonly mode: 'matching' | 'sequence';
	readonly reusable: boolean;
	readonly pool: readonly DragDropItem[];
	readonly targets: readonly DragDropTarget[];
}

export interface SimulationSpec {
	readonly [key: string]: unknown;
}

export interface CaseStudySection {
	readonly id: string;
	readonly title: LocalizedText;
	readonly content: LocalizedText;
}

export interface CaseStudy {
	readonly id: string;
	readonly title: LocalizedText;
	readonly sections: readonly CaseStudySection[];
}

export interface QuestionSeries {
	readonly id: string;
	readonly title: LocalizedText;
	readonly scenario?: LocalizedText | null;
}

interface ExamQuestionBase {
	readonly id: string;
	readonly topicId: string;
	readonly caseStudyId?: string;
	readonly seriesId?: string;
	readonly index: number;
	readonly prompt: LocalizedText;
	readonly answerKey: AnswerValue | null;
	readonly maxPoints: number;
	readonly explanation: LocalizedText;
	readonly keywords: LocalizedText<readonly string[]>;
}

export interface ChoiceExamQuestion extends ExamQuestionBase {
	readonly questionType: 'single_choice' | 'multiple_choice';
	readonly spec: ChoiceSpec;
}

export interface HotspotExamQuestion extends ExamQuestionBase {
	readonly questionType: 'hotspot';
	readonly spec: HotspotSpec;
}

export interface DragDropExamQuestion extends ExamQuestionBase {
	readonly questionType: 'drag_drop';
	readonly spec: DragDropSpec;
}

export interface SimulationExamQuestion extends ExamQuestionBase {
	readonly questionType: 'simulation';
	readonly spec: SimulationSpec;
}

export type ExamQuestion =
	ChoiceExamQuestion | HotspotExamQuestion | DragDropExamQuestion | SimulationExamQuestion;

export interface ExamAnswerRecord {
	readonly questionId: string;
	readonly submittedAnswer: AnswerValue;
	readonly earnedPoints: number;
	readonly maxPoints: number;
	readonly isCorrect: boolean;
}

export type QuestionNavStatus = 'unanswered' | 'correct' | 'incorrect';

export interface QuestionNavItem {
	readonly index: number;
	readonly status: QuestionNavStatus;
	readonly isFlagged: boolean;
}

export interface SubmitAnswerRequest {
	readonly questionId: string;
	readonly submittedAnswer: AnswerValue;
}

export interface FlagQuestionResponse {
	readonly questionId: string;
	readonly isFlagged: boolean;
}

export interface ResetQuestionResponse {
	readonly questionId: string;
	readonly reset: boolean;
}
