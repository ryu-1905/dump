import { del, get, patch, post, USE_MOCK_API } from '#lib/api/client';
import type {
	DeleteQuestionNoteResponse,
	QuestionNote,
	QuestionNotesResponse,
	VoteNoteResponse
} from '#lib/types/note';

const loadMocks = () => import('#lib/mocks/exams');

const notesPath = (examId: string, questionId: string, suffix = ''): string =>
	`/exam/${encodeURIComponent(examId)}/question/${encodeURIComponent(questionId)}/notes${suffix}`;

export const listQuestionNotes = async (
	examId: string,
	questionId: string,
	signal?: AbortSignal
): Promise<QuestionNotesResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockListQuestionNotes(examId, questionId);
	}
	return get<QuestionNotesResponse>(notesPath(examId, questionId), { signal });
};

export const createQuestionNote = async (
	examId: string,
	questionId: string,
	content: string,
	parentId?: number | null
): Promise<QuestionNote> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockCreateQuestionNote(examId, questionId, content, parentId);
	}
	return post<QuestionNote>(
		notesPath(examId, questionId),
		parentId ? { content, parentId } : { content }
	);
};

export const updateQuestionNote = async (
	examId: string,
	questionId: string,
	noteId: number,
	content: string
): Promise<QuestionNote> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockUpdateQuestionNote(examId, questionId, noteId, content);
	}
	return patch<QuestionNote>(notesPath(examId, questionId, `/${noteId}`), { content });
};

export const deleteQuestionNote = async (
	examId: string,
	questionId: string,
	noteId: number
): Promise<DeleteQuestionNoteResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockDeleteQuestionNote(examId, questionId, noteId);
	}
	return del<DeleteQuestionNoteResponse>(notesPath(examId, questionId, `/${noteId}`));
};

export const voteQuestionNote = async (
	examId: string,
	questionId: string,
	noteId: number,
	vote: -1 | 0 | 1
): Promise<VoteNoteResponse> => {
	if (USE_MOCK_API) {
		return (await loadMocks()).mockVoteQuestionNote(examId, questionId, noteId, vote);
	}
	return post<VoteNoteResponse>(notesPath(examId, questionId, `/${noteId}/vote`), { vote });
};
