export type ExamProgressStatus = 'not_started' | 'in_progress' | 'completed';

export type QuestionType =
	| 'single_choice'
	| 'multiple_choice'
	| 'hotspot'
	| 'drag_drop'
	| 'simulation';

export type QuestionFilter = 'all' | 'wrong' | 'flagged';

export type AnswerValue = string[] | Record<string, string>;

export interface ExamSummary {
	id: string;
	code: string;
	title: string;
	vendor: string;
	totalQuestions: number;
	answeredCount: number;
	lastQuestionIndex: number | null;
	updatedAt: string;
}

export interface ExamListParams {
	page?: number;
	limit?: number;
	q?: string;
	status?: 'all' | ExamProgressStatus;
}

export interface PaginatedExamsResponse {
	items: ExamSummary[];
	total: number;
	page: number;
	limit: number;
	totalPages: number;
}

export interface QuestionOption {
	id: string;
	label: string;
	text: string;
	textVi?: string;
}

export interface ChoiceSpec {
	options: QuestionOption[];
	requiredCount?: number;
}

export interface HotspotSlotChoice {
	id: string;
	text: string;
	textVi?: string;
}

export interface HotspotSlot {
	id: string;
	label: string;
	labelVi?: string;
	choices: HotspotSlotChoice[];
}

export interface HotspotSpec {
	mode: 'dropdown' | 'yes_no';
	slots: HotspotSlot[];
}

export interface DragDropItem {
	id: string;
	text: string;
	textVi?: string;
}

export interface DragDropTarget {
	id: string;
	label: string;
	labelVi?: string;
}

export interface DragDropSpec {
	mode: 'matching' | 'sequence';
	reusable: boolean;
	pool: DragDropItem[];
	targets: DragDropTarget[];
}

export interface QuestionImage {
	id: string;
	url: string;
	alt?: string;
}

export interface CaseStudySection {
	id: string;
	title: string;
	titleVi?: string;
	content: string;
	contentVi?: string;
}

export interface CaseStudy {
	id: string;
	title: string;
	titleVi?: string;
	sections: CaseStudySection[];
	images: QuestionImage[];
}

export interface ExamQuestion {
	id: string;
	topicId: string;
	caseStudyId?: string;
	index: number;
	questionType: QuestionType;
	prompt: string;
	promptVi?: string;
	spec: Record<string, unknown>;
	answerKey: AnswerValue | null;
	maxPoints: number;
	explanation: string;
	explanationVi?: string;
	keywords?: string[];
	keywordsVi?: string[];
	images: QuestionImage[];
}

export interface ExamAnswerRecord {
	questionId: string;
	submittedAnswer: AnswerValue;
	earnedPoints: number;
	maxPoints: number;
	isCorrect: boolean;
}

export interface ExamTopic {
	id: string;
	name: string;
	nameVi?: string;
	questionCount: number;
	answeredCount?: number;
	startQuestionIndex?: number;
	continueQuestionIndex?: number | null;
}

export interface ExamQuestionTypeSummary {
	questionType: QuestionType;
	questionCount: number;
	answeredCount?: number;
	startQuestionIndex?: number;
	continueQuestionIndex?: number | null;
}

export interface ExamCaseStudySummary {
	id: string;
	title: string;
	titleVi?: string;
	questionCount: number;
	answeredCount?: number;
	startQuestionIndex?: number;
	continueQuestionIndex?: number | null;
}

export interface ExamMockExamSummary {
	id: string;
	title: string;
	titleVi?: string;
	durationMinutes: number;
	passingScore: number;
	questionCount: number;
	answeredCount?: number;
	startQuestionIndex?: number;
	continueQuestionIndex?: number | null;
}

export interface ExamDetail extends ExamSummary {
	description: string;
	descriptionVi?: string;
	topics: ExamTopic[];
	questionTypes?: ExamQuestionTypeSummary[];
	caseStudies?: ExamCaseStudySummary[];
	mockExams?: ExamMockExamSummary[];
}

export type QuestionNavStatus = 'unanswered' | 'correct' | 'incorrect';

export interface QuestionNavItem {
	index: number;
	status: QuestionNavStatus;
	isFlagged: boolean;
}

export interface ExamQuestionPayload {
	exam: ExamDetail;
	totalInScope: number;
	currentIndex: number;
	question: ExamQuestion;
	caseStudy?: CaseStudy | null;
	answer: ExamAnswerRecord | null;
	isFlagged: boolean;
	navItems: QuestionNavItem[];
	answeredCount: number;
	flaggedCount: number;
}

export interface SubmitAnswerRequest {
	questionId: string;
	questionIndex: number;
	submittedAnswer: AnswerValue;
}

export interface FlagQuestionRequest {
	questionId: string;
	questionIndex: number;
}

export interface FlagQuestionResponse {
	questionId: string;
	isFlagged: boolean;
}

export interface ResetQuestionResponse {
	questionId: string;
	reset: boolean;
}

export interface ResetExamResponse {
	examId: string;
	reset: boolean;
}

export interface QuestionNote {
	id: number;
	questionId: string;
	parentId?: number | null;
	clientId: string;
	content: string;
	createdAt: string;
	updatedAt: string;
	isOwner: boolean;
	upvotes: number;
	downvotes: number;
	score: number;
	myVote: -1 | 0 | 1;
}

export interface VoteNoteResponse {
	noteId: number;
	upvotes: number;
	downvotes: number;
	score: number;
	myVote: -1 | 0 | 1;
}

export interface DeleteQuestionNoteResponse {
	id: number;
	deleted: boolean;
}

export interface MockExamTopicReport {
	id: string;
	name: string;
	nameVi?: string;
	questionCount: number;
	correctCount: number;
	earnedPoints: number;
	maxPoints: number;
	percentage: number;
}

export interface MockExamQuestionReportItem {
	order: number;
	questionId: string;
	questionIndex: number;
	topicId: string;
	topicName: string;
	topicNameVi?: string;
	status: QuestionNavStatus;
	earnedPoints: number;
	maxPoints: number;
	isFlagged: boolean;
}

export interface MockExamReport {
	examId: string;
	examCode: string;
	examTitle: string;
	mockExamId: string;
	title: string;
	titleVi?: string;
	durationMinutes: number;
	passingScore: number;
	totalQuestions: number;
	earnedPoints: number;
	totalMaxPoints: number;
	percentage: number;
	scaledScore: number;
	passed: boolean;
	pointsNeededToPass: number;
	questionsNeededToPass: number;
	topics: MockExamTopicReport[];
	questions: MockExamQuestionReportItem[];
}

export function getExamStatus(exam: ExamSummary): ExamProgressStatus {
	if (exam.answeredCount <= 0) return 'not_started';
	if (exam.answeredCount >= exam.totalQuestions) return 'completed';
	return 'in_progress';
}
