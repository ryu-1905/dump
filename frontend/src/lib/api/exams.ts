import { del, get, post, put, USE_MOCK_API } from '#lib/api/client';
import type {
	ExamAnswerRecord,
	ExamDetail,
	ExamListParams,
	ExamQuestionPayload,
	FlagQuestionResponse,
	MockExamReport,
	PaginatedExamsResponse,
	PracticeScopeParams,
	QuestionFilter,
	ResetExamResponse,
	ResetQuestionResponse,
	SubmitAnswerRequest
} from '#lib/types/exam';

const loadMocks = () => import('#lib/mocks/exams');

const questionPath = (examId: string, questionId: string, suffix: string): string =>
	`/exam/${encodeURIComponent(examId)}/question/${encodeURIComponent(questionId)}${suffix}`;

export const listExams = async (
	params: ExamListParams = {},
	signal?: AbortSignal
): Promise<PaginatedExamsResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockListExams(params);
	}

	return get<PaginatedExamsResponse>('/exams', {
		signal,
		params: {
			page: params.page,
			limit: params.limit,
			q: params.q?.trim() || undefined,
			status: params.status && params.status !== 'all' ? params.status : undefined
		}
	});
};

export const getExamOverview = async (
	examId: string,
	signal?: AbortSignal
): Promise<ExamDetail> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockGetExamOverview(examId);
	}
	return get<ExamDetail>(`/exam/${encodeURIComponent(examId)}`, { signal });
};

export const getMockExamReport = async (
	examId: string,
	mockExamId: string,
	signal?: AbortSignal
): Promise<MockExamReport> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockGetMockExamReport(examId, mockExamId);
	}
	return get<MockExamReport>(
		`/exam/${encodeURIComponent(examId)}/mock/${encodeURIComponent(mockExamId)}/report`,
		{ signal }
	);
};

export const getExamQuestion = async (
	examId: string,
	options: PracticeScopeParams & {
		readonly filter?: QuestionFilter | null;
		readonly q?: number | null;
	} = {},
	signal?: AbortSignal
): Promise<ExamQuestionPayload> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockGetExamQuestion(examId, options);
	}

	const mode = options.mode && options.mode !== 'all' ? options.mode : undefined;
	return get<ExamQuestionPayload>(`/exam/${encodeURIComponent(examId)}/questions`, {
		signal,
		params: {
			mode,
			id: mode && options.id ? options.id : undefined,
			filter: options.filter && options.filter !== 'all' ? options.filter : undefined,
			q: options.q
		}
	});
};

export const submitExamAnswer = async (
	examId: string,
	payload: SubmitAnswerRequest
): Promise<ExamAnswerRecord> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockSubmitAnswer(examId, payload);
	}
	return post<ExamAnswerRecord>(questionPath(examId, payload.questionId, '/answer'), {
		submittedAnswer: payload.submittedAnswer
	});
};

export const flagQuestion = async (
	examId: string,
	questionId: string
): Promise<FlagQuestionResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockFlagQuestion(examId, questionId);
	}
	return put<FlagQuestionResponse>(questionPath(examId, questionId, '/flag'));
};

export const unflagQuestion = async (
	examId: string,
	questionId: string
): Promise<FlagQuestionResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockUnflagQuestion(examId, questionId);
	}
	return del<FlagQuestionResponse>(questionPath(examId, questionId, '/flag'));
};

export const resetQuestionAnswer = async (
	examId: string,
	questionId: string
): Promise<ResetQuestionResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockResetQuestionAnswer(examId, questionId);
	}
	return del<ResetQuestionResponse>(questionPath(examId, questionId, '/answer'));
};

export const resetExamProgress = async (
	examId: string,
	options: PracticeScopeParams = {}
): Promise<ResetExamResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockResetExamProgress(examId, options);
	}

	const mode = options.mode && options.mode !== 'all' ? options.mode : undefined;
	return del<ResetExamResponse>(`/exam/${encodeURIComponent(examId)}/answers`, {
		params: {
			mode,
			id: mode && options.id ? options.id : undefined
		}
	});
};
