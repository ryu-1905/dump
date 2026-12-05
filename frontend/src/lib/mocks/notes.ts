import { createApiError } from '#lib/api/client';
import type {
	DeleteQuestionNoteResponse,
	QuestionNote,
	QuestionNotesResponse,
	VoteNoteResponse
} from '#lib/types/exam';

const MAX_DEPTH = 5;
const mockNotesStore = new Map<string, QuestionNote[]>();
let mockNextNoteId = 1;

const buildMockNoteTree = (flat: readonly QuestionNote[]): QuestionNote[] => {
	const byParent = new Map<number | null, QuestionNote[]>();
	for (const n of flat) {
		const pid = n.parentId ?? null;
		const bucket = byParent.get(pid) ?? [];
		bucket.push({ ...n, replies: [] });
		byParent.set(pid, bucket);
	}
	const attach = (node: QuestionNote): QuestionNote => ({
		...node,
		replies: (byParent.get(node.id) ?? []).toSorted((a, b) => a.id - b.id).map(attach)
	});
	return (byParent.get(null) ?? [])
		.toSorted((a, b) => b.score - a.score || b.id - a.id)
		.map(attach);
};

const getDepth = (list: readonly QuestionNote[], parentId: number): number | null => {
	let depth = 0;
	let current: number | null = parentId;
	const seen = new Set<number>();
	while (current !== null) {
		if (seen.has(current)) return null;
		seen.add(current);
		const found = list.find((n) => n.id === current);
		if (!found) return null;
		depth += 1;
		current = found.parentId ?? null;
	}
	return depth;
};

export const mockListQuestionNotes = (
	_examId: string,
	questionId: string
): Promise<QuestionNotesResponse> =>
	Promise.resolve({
		items: buildMockNoteTree(mockNotesStore.get(questionId) ?? []),
		maxDepth: MAX_DEPTH
	});

export const mockCreateQuestionNote = (
	_examId: string,
	questionId: string,
	content: string,
	parentId?: number | null
): Promise<QuestionNote> => {
	const trimmed = content.trim();
	if (trimmed.length < 1 || trimmed.length > 2000) {
		return Promise.reject(
			createApiError(400, 'Note content must be between 1 and 2000 characters')
		);
	}
	const list = mockNotesStore.get(questionId) ?? [];
	if (parentId !== undefined && parentId !== null) {
		const depth = getDepth(list, parentId);
		if (depth === null) return Promise.reject(createApiError(404, 'Parent note not found'));
		if (depth + 1 > MAX_DEPTH) {
			return Promise.reject(createApiError(400, `Reply depth exceeds max depth ${MAX_DEPTH}`));
		}
	}

	const now = new Date().toISOString().replace(/\.\d{3}Z$/, 'Z');
	const note: QuestionNote = {
		id: mockNextNoteId++,
		questionId,
		parentId: parentId ?? null,
		clientId: 'local-mock-user',
		content: trimmed,
		createdAt: now,
		updatedAt: now,
		isOwner: true,
		upvotes: 0,
		downvotes: 0,
		score: 0,
		myVote: 0,
		replies: []
	};
	mockNotesStore.set(questionId, [note, ...list]);
	return Promise.resolve(note);
};

export const mockUpdateQuestionNote = (
	_examId: string,
	questionId: string,
	noteId: number,
	content: string
): Promise<QuestionNote> => {
	const trimmed = content.trim();
	if (trimmed.length < 1 || trimmed.length > 2000) {
		return Promise.reject(
			createApiError(400, 'Note content must be between 1 and 2000 characters')
		);
	}
	const list = mockNotesStore.get(questionId) ?? [];
	const idx = list.findIndex((n) => n.id === noteId);
	if (idx < 0) return Promise.reject(createApiError(404, 'Note not found'));
	const updated: QuestionNote = {
		...list[idx],
		content: trimmed,
		updatedAt: new Date().toISOString().replace(/\.\d{3}Z$/, 'Z')
	};
	mockNotesStore.set(questionId, list.with(idx, updated));
	return Promise.resolve(updated);
};

export const mockDeleteQuestionNote = (
	_examId: string,
	questionId: string,
	noteId: number
): Promise<DeleteQuestionNoteResponse> => {
	const list = mockNotesStore.get(questionId) ?? [];
	const toDelete = new Set<number>([noteId]);
	let added = true;
	while (added) {
		added = false;
		for (const item of list) {
			if (
				item.parentId !== undefined &&
				item.parentId !== null &&
				toDelete.has(item.parentId) &&
				!toDelete.has(item.id)
			) {
				toDelete.add(item.id);
				added = true;
			}
		}
	}
	mockNotesStore.set(
		questionId,
		list.filter((n) => !toDelete.has(n.id))
	);
	return Promise.resolve({ id: noteId, deleted: true });
};

export const mockVoteQuestionNote = (
	_examId: string,
	questionId: string,
	noteId: number,
	vote: -1 | 0 | 1
): Promise<VoteNoteResponse> => {
	const list = mockNotesStore.get(questionId) ?? [];
	const idx = list.findIndex((n) => n.id === noteId);
	if (idx < 0) return Promise.reject(createApiError(404, 'Note not found'));
	const prev = list[idx];
	const nextUp = prev.upvotes - (prev.myVote === 1 ? 1 : 0) + (vote === 1 ? 1 : 0);
	const nextDown = prev.downvotes - (prev.myVote === -1 ? 1 : 0) + (vote === -1 ? 1 : 0);
	const nextScore = nextUp - nextDown;
	mockNotesStore.set(
		questionId,
		list.with(idx, {
			...prev,
			upvotes: nextUp,
			downvotes: nextDown,
			score: nextScore,
			myVote: vote
		})
	);
	return Promise.resolve({
		noteId,
		upvotes: nextUp,
		downvotes: nextDown,
		score: nextScore,
		myVote: vote
	});
};
