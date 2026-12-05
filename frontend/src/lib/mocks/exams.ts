import { createApiError } from '#lib/api/client';
import { MOCK_EXAMS } from '#lib/mocks/fixtures';
import {
	buildExamDetail,
	buildMockQuestions,
	buildMockTopics,
	buildSeededAnswers,
	resolveScopeQuestions
} from '#lib/mocks/generators';
import { mergeExamWithProgress, readProgressStore, writeProgressStore } from '#lib/mocks/store';
import {
	getExamStatus,
	type ExamAnswerRecord,
	type ExamDetail,
	type ExamListParams,
	type ExamQuestionPayload,
	type FlagQuestionResponse,
	type PaginatedExamsResponse,
	type PracticeScopeParams,
	type QuestionFilter,
	type QuestionNavItem,
	type QuestionNavStatus,
	type ResetExamResponse,
	type ResetQuestionResponse,
	type SubmitAnswerRequest
} from '#lib/types/exam';

export * from '#lib/mocks/notes';
export * from '#lib/mocks/report';

export const mockListExams = (params: ExamListParams = {}): Promise<PaginatedExamsResponse> => {
	const page = Math.max(1, params.page ?? 1);
	const limit = Math.max(1, params.limit ?? 6);
	const query = (params.q ?? '').trim().toLowerCase();
	const status = params.status ?? 'all';
	const store = readProgressStore();

	const merged = MOCK_EXAMS.map((exam) => mergeExamWithProgress(exam, store[exam.id]));

	const filtered = merged.filter((exam) => {
		if (status !== 'all' && getExamStatus(exam) !== status) return false;
		if (!query) return true;
		return (
			exam.code.toLowerCase().includes(query) ||
			exam.title.toLowerCase().includes(query) ||
			exam.vendor.toLowerCase().includes(query)
		);
	});

	const total = filtered.length;
	const totalPages = Math.max(1, Math.ceil(total / limit));
	const safePage = Math.min(page, totalPages);
	const start = (safePage - 1) * limit;

	return Promise.resolve({
		items: filtered.slice(start, start + limit),
		total,
		page: safePage,
		limit,
		totalPages
	});
};

export const mockGetExamOverview = (examId: string): Promise<ExamDetail> => {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(createApiError(404, `Exam "${examId}" not found`));
	}

	const store = readProgressStore();
	const entry = store[examId];
	const summary = mergeExamWithProgress(baseExam, entry);
	const rawTopics = buildMockTopics(summary);
	const questions = buildMockQuestions(summary, rawTopics);
	const answers = entry?.answers ?? buildSeededAnswers(baseExam, questions);

	return Promise.resolve(buildExamDetail(examId, summary, rawTopics, questions, answers));
};

export const mockGetExamQuestion = (
	examId: string,
	options: PracticeScopeParams & {
		readonly filter?: QuestionFilter | null;
		readonly q?: number | null;
	} = {}
): Promise<ExamQuestionPayload> => {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(createApiError(404, `Exam "${examId}" not found`));
	}

	const store = readProgressStore();
	const existing = store[examId];
	const summary = mergeExamWithProgress(baseExam, existing);
	const topics = buildMockTopics(summary);
	const allQuestions = buildMockQuestions(summary, topics);
	const answers = existing?.answers ?? buildSeededAnswers(baseExam, allQuestions);
	const flags = existing?.flags ?? [];
	const flagSet = new Set(flags);

	const scopedQuestions = resolveScopeQuestions(allQuestions, options, answers, flagSet);
	if (scopedQuestions.length === 0) {
		return Promise.reject(createApiError(404, 'No matching questions found for this exam/filter'));
	}

	const mode = options.mode && options.mode !== 'all' ? options.mode : 'all';
	let scopePos = 0;
	if (options.q && Number.isInteger(options.q)) {
		const found = scopedQuestions.findIndex((item) => item.index === options.q);
		if (found >= 0) scopePos = found;
	} else if (
		mode === 'all' &&
		(!options.filter || options.filter === 'all') &&
		summary.lastQuestionIndex
	) {
		const found = scopedQuestions.findIndex((item) => item.index === summary.lastQuestionIndex);
		if (found >= 0) scopePos = found;
	}

	const question = scopedQuestions[scopePos];
	const shouldUpdateLast = mode === 'all' && (!options.filter || options.filter === 'all');
	if (shouldUpdateLast) {
		store[examId] = {
			lastQuestionIndex: question.index,
			answers,
			flags
		};
		writeProgressStore(store);
	}

	const nextSummary = shouldUpdateLast
		? { ...summary, lastQuestionIndex: question.index }
		: summary;
	const exam = buildExamDetail(examId, nextSummary, topics, allQuestions, answers);

	const navItems: QuestionNavItem[] = scopedQuestions.map((item) => {
		const rec = answers[item.id];
		const status: QuestionNavStatus = !rec ? 'unanswered' : rec.isCorrect ? 'correct' : 'incorrect';
		return { index: item.index, status, isFlagged: flagSet.has(item.id) };
	});

	return Promise.resolve({
		exam,
		totalInScope: scopedQuestions.length,
		currentIndex: question.index,
		question,
		caseStudy: null,
		answer: answers[question.id] ?? null,
		isFlagged: flagSet.has(question.id),
		navItems,
		answeredCount: Object.keys(answers).length,
		flaggedCount: flagSet.size
	});
};

export const mockSubmitAnswer = (
	examId: string,
	payload: SubmitAnswerRequest
): Promise<ExamAnswerRecord> => {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(createApiError(404, `Exam "${examId}" not found`));
	}

	const questions = buildMockQuestions(baseExam, buildMockTopics(baseExam));
	const question = questions.find((q) => q.id === payload.questionId);
	if (!question) {
		return Promise.reject(createApiError(404, `Question "${payload.questionId}" not found`));
	}

	const expected = Array.isArray(question.answerKey) ? [...question.answerKey].toSorted() : [];
	const actual = Array.isArray(payload.submittedAnswer)
		? [...payload.submittedAnswer].toSorted()
		: [];

	if (question.questionType === 'single_choice' && actual.length !== 1) {
		return Promise.reject(
			createApiError(400, 'single-choice question requires exactly one selected option')
		);
	}
	if (question.questionType === 'multiple_choice') {
		const requiredCount = question.spec.requiredCount ?? expected.length;
		if (actual.length !== requiredCount) {
			return Promise.reject(
				createApiError(
					400,
					`multiple-choice question requires exactly ${requiredCount} selected options`
				)
			);
		}
	}

	const isCorrect =
		expected.length === actual.length && expected.every((val, i) => val === actual[i]);
	const matches = actual.filter((val) => expected.includes(val)).length;
	const earnedPoints = isCorrect
		? question.maxPoints
		: Math.min(matches, Math.max(0, question.maxPoints - 1));

	const record: ExamAnswerRecord = {
		questionId: payload.questionId,
		submittedAnswer: payload.submittedAnswer,
		earnedPoints,
		maxPoints: question.maxPoints,
		isCorrect
	};

	const store = readProgressStore();
	const current = store[examId] ?? {
		lastQuestionIndex: baseExam.lastQuestionIndex,
		answers: buildSeededAnswers(baseExam, questions),
		flags: []
	};
	store[examId] = {
		lastQuestionIndex: question.index,
		answers: {
			...current.answers,
			[payload.questionId]: record
		},
		flags: current.flags
	};
	writeProgressStore(store);

	return Promise.resolve(record);
};

const updateQuestionFlag = (
	examId: string,
	questionId: string,
	flagged: boolean
): Promise<FlagQuestionResponse> => {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(createApiError(404, `Exam "${examId}" not found`));
	}
	const store = readProgressStore();
	const questions = buildMockQuestions(baseExam, buildMockTopics(baseExam));
	const current = store[examId] ?? {
		lastQuestionIndex: baseExam.lastQuestionIndex,
		answers: buildSeededAnswers(baseExam, questions),
		flags: []
	};
	const nextFlags = new Set(current.flags);
	if (flagged) nextFlags.add(questionId);
	else nextFlags.delete(questionId);
	store[examId] = { ...current, flags: [...nextFlags] };
	writeProgressStore(store);
	return Promise.resolve({ questionId, isFlagged: flagged });
};

export const mockFlagQuestion = (
	examId: string,
	questionId: string
): Promise<FlagQuestionResponse> => updateQuestionFlag(examId, questionId, true);

export const mockUnflagQuestion = (
	examId: string,
	questionId: string
): Promise<FlagQuestionResponse> => updateQuestionFlag(examId, questionId, false);

export const mockResetQuestionAnswer = (
	examId: string,
	questionId: string
): Promise<ResetQuestionResponse> => {
	const store = readProgressStore();
	const entry = store[examId];
	if (entry?.answers[questionId]) {
		const nextAnswers = { ...entry.answers };
		delete nextAnswers[questionId];
		store[examId] = { ...entry, answers: nextAnswers };
		writeProgressStore(store);
	}
	return Promise.resolve({ questionId, reset: true });
};

export const mockResetExamProgress = (
	examId: string,
	options: PracticeScopeParams = {}
): Promise<ResetExamResponse> => {
	const baseExam = MOCK_EXAMS.find((item) => item.id === examId);
	if (!baseExam) {
		return Promise.reject(createApiError(404, `Exam "${examId}" not found`));
	}

	const store = readProgressStore();
	const mode = options.mode && options.mode !== 'all' ? options.mode : 'all';
	const existing = store[examId];

	if (mode === 'all') {
		// Preserve user flags even on full reset.
		store[examId] = { lastQuestionIndex: null, answers: {}, flags: existing?.flags ?? [] };
		writeProgressStore(store);
		return Promise.resolve({ examId, reset: true });
	}

	const topics = buildMockTopics(baseExam);
	const allQuestions = buildMockQuestions(baseExam, topics);
	const currentAnswers = existing?.answers ?? buildSeededAnswers(baseExam, allQuestions);
	const flags = existing?.flags ?? [];
	const targetIds = new Set(
		resolveScopeQuestions(allQuestions, options, currentAnswers, new Set(flags)).map((q) => q.id)
	);
	const nextAnswers = { ...currentAnswers };
	for (const qid of targetIds) {
		delete nextAnswers[qid];
	}
	store[examId] = {
		lastQuestionIndex: existing?.lastQuestionIndex ?? baseExam.lastQuestionIndex,
		answers: nextAnswers,
		flags
	};
	writeProgressStore(store);

	return Promise.resolve({ examId, reset: true });
};
