<script lang="ts">
	import { untrack } from 'svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import {
		createQuestionNote,
		deleteQuestionNote,
		listQuestionNotes,
		updateQuestionNote,
		voteQuestionNote
	} from '#lib/api/notes';
	import MarkdownNoteEditor from '#lib/components/practice/MarkdownNoteEditor.svelte';
	import NoteItem from '#lib/components/practice/NoteItem.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ConfirmModal from '#lib/components/ui/ConfirmModal.svelte';
	import {
		appendReplyToTree,
		countAllNotes,
		removeNoteFromTree,
		updateNoteInTree
	} from '#lib/utils/note-tree';
	import type { QuestionNote } from '#lib/types/exam';

	interface Props {
		examId: string;
		questionId: string;
	}

	let { examId, questionId }: Props = $props();

	let notes = $state.raw<readonly QuestionNote[]>([]);
	let maxDepth = $state(5);
	let loading = $state(true);
	let saving = $state(false);
	let error = $state<string | null>(null);
	let draft = $state('');

	let editingNoteId = $state<number | null>(null);
	let editDraft = $state('');
	let replyingToId = $state<number | null>(null);
	let replyDraft = $state('');
	let busyNoteIds = new SvelteSet<number>();
	let pendingDeleteId = $state<number | null>(null);
	let deleteError = $state<string | null>(null);

	let activeController: AbortController | null = null;
	let requestToken = 0;

	let totalCommentCount = $derived(countAllNotes(notes));

	const setNoteBusy = (noteId: number, busy: boolean) => {
		if (busy) busyNoteIds.add(noteId);
		else busyNoteIds.delete(noteId);
	};

	const loadNotes = async (eId: string, qId: string) => {
		activeController?.abort();
		const controller = new AbortController();
		activeController = controller;
		const token = ++requestToken;

		notes = [];
		draft = '';
		editingNoteId = null;
		editDraft = '';
		replyingToId = null;
		replyDraft = '';
		pendingDeleteId = null;
		deleteError = null;
		busyNoteIds.clear();
		loading = true;
		saving = false;
		error = null;

		try {
			const res = await listQuestionNotes(eId, qId, controller.signal);
			if (token !== requestToken) return;
			notes = res.items;
			maxDepth = res.maxDepth;
		} catch (err) {
			if (token !== requestToken || controller.signal.aborted) return;
			error = err instanceof Error ? err.message : 'Failed to load notes';
		} finally {
			if (token === requestToken) loading = false;
		}
	};

	$effect(() => {
		if (!examId || !questionId) return;
		const eId = examId;
		const qId = questionId;
		untrack(() => {
			void loadNotes(eId, qId);
		});
		return () => {
			activeController?.abort();
		};
	});

	const handleAddNote = async () => {
		const trimmed = draft.trim();
		if (!trimmed || saving) return;
		const targetQid = questionId;
		const token = requestToken;
		saving = true;
		error = null;
		try {
			const created = await createQuestionNote(examId, targetQid, trimmed);
			if (token !== requestToken || questionId !== targetQid) return;
			notes = [...notes, created];
			draft = '';
		} catch (err) {
			if (token === requestToken) error = err instanceof Error ? err.message : 'Failed to add note';
		} finally {
			if (token === requestToken) saving = false;
		}
	};

	const handleAddReply = async (parentId: number) => {
		const trimmed = replyDraft.trim();
		if (!trimmed || busyNoteIds.has(parentId)) return;
		const targetQid = questionId;
		const token = requestToken;
		setNoteBusy(parentId, true);
		error = null;
		try {
			const created = await createQuestionNote(examId, targetQid, trimmed, parentId);
			if (token !== requestToken || questionId !== targetQid) return;
			notes = appendReplyToTree(notes, parentId, created);
			replyingToId = null;
			replyDraft = '';
		} catch (err) {
			if (token === requestToken)
				error = err instanceof Error ? err.message : 'Failed to add reply';
		} finally {
			setNoteBusy(parentId, false);
		}
	};

	const handleSaveEdit = async (noteId: number) => {
		const trimmed = editDraft.trim();
		if (!trimmed || busyNoteIds.has(noteId)) return;
		const targetQid = questionId;
		const token = requestToken;
		setNoteBusy(noteId, true);
		error = null;
		try {
			const updated = await updateQuestionNote(examId, targetQid, noteId, trimmed);
			if (token !== requestToken || questionId !== targetQid) return;
			notes = updateNoteInTree(notes, noteId, (existing) => ({
				...updated,
				replies: existing.replies
			}));
			editingNoteId = null;
			editDraft = '';
		} catch (err) {
			if (token === requestToken) {
				error = err instanceof Error ? err.message : 'Failed to update note';
			}
		} finally {
			setNoteBusy(noteId, false);
		}
	};

	const confirmDelete = async () => {
		const noteId = pendingDeleteId;
		if (noteId === null || busyNoteIds.has(noteId)) return;
		const targetQid = questionId;
		const token = requestToken;
		setNoteBusy(noteId, true);
		deleteError = null;
		try {
			await deleteQuestionNote(examId, targetQid, noteId);
			if (token !== requestToken || questionId !== targetQid) return;
			notes = removeNoteFromTree(notes, noteId);
			pendingDeleteId = null;
		} catch (err) {
			if (token === requestToken) {
				deleteError = err instanceof Error ? err.message : 'Failed to delete note';
			}
		} finally {
			setNoteBusy(noteId, false);
		}
	};

	const handleVote = async (item: QuestionNote, dir: -1 | 1) => {
		if (busyNoteIds.has(item.id)) return;
		const targetQid = questionId;
		const token = requestToken;
		const nextVote: -1 | 0 | 1 = item.myVote === dir ? 0 : dir;
		setNoteBusy(item.id, true);
		error = null;
		try {
			const res = await voteQuestionNote(examId, targetQid, item.id, nextVote);
			if (token !== requestToken || questionId !== targetQid) return;
			notes = updateNoteInTree(notes, item.id, (n) => ({
				...n,
				upvotes: res.upvotes,
				downvotes: res.downvotes,
				score: res.score,
				myVote: res.myVote
			}));
		} catch (err) {
			if (token === requestToken) error = err instanceof Error ? err.message : 'Failed to vote';
		} finally {
			setNoteBusy(item.id, false);
		}
	};
</script>

<div class="space-y-4 rounded-xl border border-border bg-surface p-5">
	<div class="flex items-center justify-between gap-2">
		<h2 class="text-sm font-semibold text-text">
			Community Notes ({totalCommentCount})
		</h2>
		<span class="text-xs text-text-muted">Sorted by highest votes</span>
	</div>

	<div class="space-y-2">
		<MarkdownNoteEditor
			bind:value={draft}
			rows={3}
			maxlength={2000}
			disabled={saving}
			placeholder="Share an explanation, tip, or mnemonic... (Markdown & images supported)"
		/>
		<div class="flex items-center justify-between gap-2">
			<span class="text-xs text-text-muted">{draft.trim().length} / 2000</span>
			<Button
				variant="primary"
				disabled={saving || draft.trim().length === 0}
				onclick={() => void handleAddNote()}
			>
				{saving ? 'Posting...' : 'Add Note'}
			</Button>
		</div>
	</div>

	{#if error}
		<p role="alert" class="text-xs text-red-400">{error}</p>
	{/if}

	{#if loading}
		<div class="h-16 animate-pulse rounded-lg border border-border bg-bg"></div>
	{:else if notes.length === 0}
		<p class="text-xs text-text-muted">No notes yet. Be the first to share a note!</p>
	{:else}
		<div class="space-y-3">
			{#each notes as item (item.id)}
				<NoteItem
					note={item}
					depth={1}
					{maxDepth}
					{editingNoteId}
					{editDraft}
					{replyingToId}
					{replyDraft}
					{busyNoteIds}
					onstartedit={(n: QuestionNote) => {
						replyingToId = null;
						replyDraft = '';
						editingNoteId = n.id;
						editDraft = n.content;
					}}
					oncanceledit={() => {
						editingNoteId = null;
						editDraft = '';
					}}
					onsaveedit={(id: number) => void handleSaveEdit(id)}
					onupdateeditdraft={(val: string) => (editDraft = val)}
					onrequestdelete={(id: number) => {
						deleteError = null;
						pendingDeleteId = id;
					}}
					onvote={(n: QuestionNote, dir: -1 | 1) => void handleVote(n, dir)}
					onstartreply={(id: number) => {
						editingNoteId = null;
						editDraft = '';
						replyingToId = id;
						replyDraft = '';
					}}
					oncancelreply={() => {
						replyingToId = null;
						replyDraft = '';
					}}
					onsubmitreply={(pid: number) => void handleAddReply(pid)}
					onupdatereplydraft={(val: string) => (replyDraft = val)}
				/>
			{/each}
		</div>
	{/if}
</div>

{#if pendingDeleteId !== null}
	<ConfirmModal
		title="Delete note?"
		message="This permanently deletes your note and any replies attached to it."
		confirmLabel="Delete note"
		busy={busyNoteIds.has(pendingDeleteId)}
		error={deleteError}
		oncancel={() => {
			deleteError = null;
			pendingDeleteId = null;
		}}
		onconfirm={() => void confirmDelete()}
	/>
{/if}
