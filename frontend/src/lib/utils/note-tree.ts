import type { QuestionNote } from '#lib/types/exam';

export const countAllNotes = (list: readonly QuestionNote[]): number => {
	let count = 0;
	for (const n of list) {
		count += 1 + countAllNotes(n.replies);
	}
	return count;
};

export const appendReplyToTree = (
	list: readonly QuestionNote[],
	parentId: number,
	created: QuestionNote
): QuestionNote[] =>
	list.map((n) =>
		n.id === parentId
			? { ...n, replies: [...n.replies, created] }
			: n.replies.length > 0
				? { ...n, replies: appendReplyToTree(n.replies, parentId, created) }
				: n
	);

export const updateNoteInTree = (
	list: readonly QuestionNote[],
	noteId: number,
	updater: (n: QuestionNote) => QuestionNote
): QuestionNote[] =>
	list.map((n) =>
		n.id === noteId
			? updater(n)
			: n.replies.length > 0
				? { ...n, replies: updateNoteInTree(n.replies, noteId, updater) }
				: n
	);

export const removeNoteFromTree = (list: readonly QuestionNote[], noteId: number): QuestionNote[] =>
	list
		.filter((n) => n.id !== noteId)
		.map((n) =>
			n.replies.length > 0 ? { ...n, replies: removeNoteFromTree(n.replies, noteId) } : n
		);
