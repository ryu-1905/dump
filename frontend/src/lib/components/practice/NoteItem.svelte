<script lang="ts">
	import MarkdownNoteEditor from '#lib/components/practice/MarkdownNoteEditor.svelte';
	import NoteItem from '#lib/components/practice/NoteItem.svelte';
	import NoteMarkdown from '#lib/components/practice/NoteMarkdown.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { formatLocalDateTime } from '#lib/utils/format';
	import type { QuestionNote } from '#lib/types/exam';

	interface Props {
		note: QuestionNote;
		depth: number;
		maxDepth: number;
		editingNoteId: number | null;
		editDraft: string;
		replyingToId: number | null;
		replyDraft: string;
		busyNoteIds: ReadonlySet<number>;
		onstartedit: (note: QuestionNote) => void;
		oncanceledit: () => void;
		onsaveedit: (noteId: number) => void;
		onupdateeditdraft: (val: string) => void;
		onrequestdelete: (noteId: number) => void;
		onvote: (note: QuestionNote, dir: -1 | 1) => void;
		onstartreply: (noteId: number) => void;
		oncancelreply: () => void;
		onsubmitreply: (parentId: number) => void;
		onupdatereplydraft: (val: string) => void;
	}

	let {
		note,
		depth,
		maxDepth,
		editingNoteId,
		editDraft,
		replyingToId,
		replyDraft,
		busyNoteIds,
		onstartedit,
		oncanceledit,
		onsaveedit,
		onupdateeditdraft,
		onrequestdelete,
		onvote,
		onstartreply,
		oncancelreply,
		onsubmitreply,
		onupdatereplydraft
	}: Props = $props();

	let isBusy = $derived(busyNoteIds.has(note.id));
	let canReply = $derived(depth < maxDepth);
	let voteButtons = $derived([
		{
			dir: 1 as const,
			active: note.myVote === 1,
			symbol: '▲',
			count: note.upvotes,
			ariaLabel: `Upvote note (${note.upvotes})`,
			activeClass: 'border-emerald-500/50 bg-emerald-500/15 text-emerald-300'
		},
		{
			dir: -1 as const,
			active: note.myVote === -1,
			symbol: '▼',
			count: note.downvotes,
			ariaLabel: `Downvote note (${note.downvotes})`,
			activeClass: 'border-red-500/50 bg-red-500/15 text-red-300'
		}
	]);
</script>

<div class="rounded-lg border border-border bg-bg p-3.5">
	<div class="flex flex-wrap items-center justify-between gap-2 text-xs">
		<div class="flex flex-wrap items-center gap-2">
			<span class="font-mono font-medium text-text">{note.clientId}</span>
			{#if note.isOwner}
				<span class="rounded bg-accent/15 px-1.5 py-0.5 text-[10px] font-semibold text-accent">
					You
				</span>
			{/if}
			<span class="text-text-muted">{formatLocalDateTime(note.createdAt)}</span>
			{#if note.updatedAt !== note.createdAt}
				<span class="text-text-muted/70">(edited)</span>
			{/if}
		</div>

		{#if note.isOwner}
			<div class="flex items-center gap-2">
				<button
					type="button"
					disabled={isBusy}
					onclick={() => onstartedit(note)}
					class="cursor-pointer text-text-muted transition-colors hover:text-text disabled:opacity-40"
				>
					Edit
				</button>
				<button
					type="button"
					disabled={isBusy}
					onclick={() => onrequestdelete(note.id)}
					class="cursor-pointer text-red-400/80 transition-colors hover:text-red-300 disabled:opacity-40"
				>
					Delete
				</button>
			</div>
		{/if}
	</div>

	{#if editingNoteId === note.id}
		<div class="mt-2.5 space-y-2">
			<MarkdownNoteEditor
				rows={2}
				maxlength={2000}
				compact
				surfaceBg="surface"
				disabled={isBusy}
				placeholder="Update your note..."
				bind:value={() => editDraft, onupdateeditdraft}
			/>
			<div class="flex items-center justify-between gap-2">
				<span class="text-[11px] text-text-muted">{editDraft.trim().length} / 2000</span>
				<div class="flex items-center gap-2">
					<Button variant="secondary" size="sm" disabled={isBusy} onclick={oncanceledit}>
						Cancel
					</Button>
					<Button
						variant="primary"
						size="sm"
						disabled={isBusy || editDraft.trim().length === 0}
						onclick={() => onsaveedit(note.id)}
					>
						{isBusy ? 'Saving...' : 'Save'}
					</Button>
				</div>
			</div>
		</div>
	{:else}
		<div class="mt-2">
			<NoteMarkdown content={note.content} />
		</div>

		<div class="mt-2.5 flex flex-wrap items-center justify-between gap-2 text-xs">
			<div class="flex items-center gap-2">
				{#each voteButtons as btn (btn.dir)}
					<button
						type="button"
						disabled={isBusy}
						aria-pressed={btn.active}
						aria-label={btn.ariaLabel}
						onclick={() => onvote(note, btn.dir)}
						class={[
							'inline-flex cursor-pointer items-center gap-1 rounded border px-2 py-0.5 transition-colors disabled:opacity-40',
							btn.active
								? btn.activeClass
								: 'border-border bg-surface text-text-muted hover:text-text'
						]}
					>
						<span>{btn.symbol}</span>
						<span>{btn.count}</span>
					</button>
				{/each}
				<span class="text-text-muted">Score: {note.score}</span>
			</div>

			{#if canReply}
				<button
					type="button"
					disabled={isBusy}
					onclick={() => (replyingToId === note.id ? oncancelreply() : onstartreply(note.id))}
					class="cursor-pointer text-text-muted transition-colors hover:text-text disabled:opacity-40"
				>
					{replyingToId === note.id ? 'Close' : 'Reply'}
				</button>
			{/if}
		</div>
	{/if}

	{#if replyingToId === note.id && canReply}
		<div class="mt-3 space-y-2 border-l-2 border-border pl-3">
			<MarkdownNoteEditor
				rows={2}
				maxlength={2000}
				compact
				surfaceBg="surface"
				disabled={isBusy}
				placeholder="Write a reply..."
				bind:value={() => replyDraft, onupdatereplydraft}
			/>
			<div class="flex items-center justify-between gap-2">
				<span class="text-[11px] text-text-muted">{replyDraft.trim().length} / 2000</span>
				<div class="flex items-center gap-2">
					<Button variant="secondary" size="sm" disabled={isBusy} onclick={oncancelreply}>
						Cancel
					</Button>
					<Button
						variant="primary"
						size="sm"
						disabled={isBusy || replyDraft.trim().length === 0}
						onclick={() => onsubmitreply(note.id)}
					>
						{isBusy ? 'Posting...' : 'Reply'}
					</Button>
				</div>
			</div>
		</div>
	{/if}

	{#if note.replies.length > 0}
		<div class="mt-3 space-y-2.5 border-l-2 border-border/80 pl-3.5">
			{#each note.replies as reply (reply.id)}
				<NoteItem
					note={reply}
					depth={depth + 1}
					{maxDepth}
					{editingNoteId}
					{editDraft}
					{replyingToId}
					{replyDraft}
					{busyNoteIds}
					{onstartedit}
					{oncanceledit}
					{onsaveedit}
					{onupdateeditdraft}
					{onrequestdelete}
					{onvote}
					{onstartreply}
					{oncancelreply}
					{onsubmitreply}
					{onupdatereplydraft}
				/>
			{/each}
		</div>
	{/if}
</div>
