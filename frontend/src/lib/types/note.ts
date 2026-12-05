export interface QuestionNote {
	readonly id: number;
	readonly questionId: string;
	readonly parentId?: number | null;
	readonly clientId: string;
	readonly content: string;
	readonly createdAt: string;
	readonly updatedAt: string;
	readonly isOwner: boolean;
	readonly upvotes: number;
	readonly downvotes: number;
	readonly score: number;
	readonly myVote: -1 | 0 | 1;
	readonly replies: readonly QuestionNote[];
}

export interface QuestionNotesResponse {
	readonly items: readonly QuestionNote[];
	readonly maxDepth: number;
}

export interface VoteNoteResponse {
	readonly noteId: number;
	readonly upvotes: number;
	readonly downvotes: number;
	readonly score: number;
	readonly myVote: -1 | 0 | 1;
}

export interface DeleteQuestionNoteResponse {
	readonly id: number;
	readonly deleted: boolean;
}
