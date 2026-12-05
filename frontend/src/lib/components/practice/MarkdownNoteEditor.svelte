<script lang="ts">
	import { tick } from 'svelte';
	import MarkdownInsertDialog from '#lib/components/practice/MarkdownInsertDialog.svelte';
	import NoteMarkdown from '#lib/components/practice/NoteMarkdown.svelte';
	import {
		cycleHeadingLine,
		encodeMarkdownUrl,
		escapeMarkdownLinkLabel,
		toggleBulletLine,
		toggleQuoteLine,
		transformLinesText,
		wrapSelectionText,
		type EditResult
	} from '#lib/utils/markdown-edit';
	import { safeHttpUrl } from '#lib/utils/markdown-url';

	interface Props {
		value: string;
		maxlength?: number;
		rows?: number;
		placeholder?: string;
		compact?: boolean;
		disabled?: boolean;
		surfaceBg?: 'bg' | 'surface';
	}

	let {
		value = $bindable(''),
		maxlength = 2000,
		rows = 3,
		placeholder = '',
		compact = false,
		disabled = false,
		surfaceBg = 'bg'
	}: Props = $props();

	let textareaEl = $state<HTMLTextAreaElement | null>(null);
	let selStart = $state(0);
	let selEnd = $state(0);
	let clampedStart = $derived(Math.min(selStart, value.length));
	let clampedEnd = $derived(Math.min(selEnd, value.length));
	let hasSelection = $derived(clampedEnd > clampedStart);
	let mode = $state<'write' | 'preview'>('write');

	let activeDialog = $state<'link' | 'image' | null>(null);
	let savedStart = $state(0);
	let savedEnd = $state(0);
	let linkText = $state('');
	let dialogUrl = $state('');
	let dialogError = $state<string | null>(null);

	const syncSelection = () => {
		if (!textareaEl) return;
		selStart = textareaEl.selectionStart ?? 0;
		selEnd = textareaEl.selectionEnd ?? 0;
	};

	const applyResult = async (res: EditResult | null) => {
		if (!res) return;
		value = res.value;
		selStart = res.selStart;
		selEnd = res.selEnd;
		await tick();
		textareaEl?.focus();
		textareaEl?.setSelectionRange(res.selStart, res.selEnd);
	};

	const openDialog = (kind: 'link' | 'image') => {
		syncSelection();
		savedStart = Math.min(selStart, value.length);
		savedEnd = Math.min(selEnd, value.length);
		dialogError = null;
		dialogUrl = '';
		linkText = kind === 'link' ? value.slice(savedStart, savedEnd) : '';
		activeDialog = kind;
	};

	const submitDialog = () => {
		const validUrl = safeHttpUrl(dialogUrl);
		if (!validUrl) {
			dialogError = 'Please enter a valid http:// or https:// URL.';
			return;
		}
		const encodedUrl = encodeMarkdownUrl(validUrl);
		const snippet =
			activeDialog === 'link'
				? `[${escapeMarkdownLinkLabel(linkText.trim() || validUrl)}](${encodedUrl})`
				: `![image](${encodedUrl})`;

		const next = value.slice(0, savedStart) + snippet + value.slice(savedEnd);
		if (next.length > maxlength) {
			dialogError = `Adding this exceeds the ${maxlength}-character limit.`;
			return;
		}
		const caret = savedStart + snippet.length;
		activeDialog = null;
		void applyResult({ value: next, selStart: caret, selEnd: caret });
	};

	const toolbarButtons = $derived([
		{
			id: 'heading',
			label: 'H',
			title: 'Cycle heading (# / ## / ###)',
			ariaLabel: 'Cycle heading',
			requiresSelection: false,
			action: () =>
				void applyResult(
					transformLinesText(
						value,
						clampedStart,
						clampedEnd,
						(line) => cycleHeadingLine(line),
						() => false,
						maxlength
					)
				)
		},
		{
			id: 'bold',
			label: 'B',
			title: 'Bold (select text first)',
			ariaLabel: 'Bold selected text',
			requiresSelection: true,
			extraClass: 'font-bold',
			action: () =>
				void applyResult(wrapSelectionText(value, clampedStart, clampedEnd, '**', '**', maxlength))
		},
		{
			id: 'italic',
			label: 'I',
			title: 'Italic (select text first)',
			ariaLabel: 'Italicize selected text',
			requiresSelection: true,
			extraClass: 'italic',
			action: () =>
				void applyResult(wrapSelectionText(value, clampedStart, clampedEnd, '*', '*', maxlength))
		},
		{
			id: 'code',
			label: '</>',
			title: 'Inline code (select text first)',
			ariaLabel: 'Format selected text as code',
			requiresSelection: true,
			extraClass: 'font-mono',
			action: () =>
				void applyResult(wrapSelectionText(value, clampedStart, clampedEnd, '`', '`', maxlength))
		},
		{
			id: 'list',
			label: '• List',
			title: 'Toggle bullet list',
			ariaLabel: 'Toggle bullet list',
			requiresSelection: false,
			action: () =>
				void applyResult(
					transformLinesText(
						value,
						clampedStart,
						clampedEnd,
						toggleBulletLine,
						(lines) => lines.every((l) => l.startsWith('- ')),
						maxlength
					)
				)
		},
		{
			id: 'quote',
			label: '> Quote',
			title: 'Toggle quote',
			ariaLabel: 'Toggle blockquote',
			requiresSelection: false,
			action: () =>
				void applyResult(
					transformLinesText(
						value,
						clampedStart,
						clampedEnd,
						toggleQuoteLine,
						(lines) => lines.every((l) => l.startsWith('>')),
						maxlength
					)
				)
		},
		{
			id: 'link',
			label: 'Link',
			title: 'Insert link',
			ariaLabel: 'Insert link',
			requiresSelection: false,
			action: () => openDialog('link')
		},
		{
			id: 'image',
			label: 'Image',
			title: 'Insert image from URL or Google Drive',
			ariaLabel: 'Insert image',
			requiresSelection: false,
			action: () => openDialog('image')
		}
	]);
</script>

<div
	class={[
		'overflow-hidden rounded-lg border border-border focus-within:border-accent',
		surfaceBg === 'surface' ? 'bg-surface' : 'bg-bg'
	]}
>
	<div
		class="flex flex-wrap items-center justify-between gap-2 border-b border-border bg-surface/40 px-2.5 py-1.5"
	>
		<div class="flex flex-wrap items-center gap-1">
			{#each toolbarButtons as btn (btn.id)}
				{@const btnDisabled =
					disabled || mode === 'preview' || (btn.requiresSelection && !hasSelection)}
				<button
					type="button"
					disabled={btnDisabled}
					title={btn.title}
					aria-label={btn.ariaLabel}
					onmousedown={(e) => {
						e.preventDefault();
						btn.action();
					}}
					class={[
						'cursor-pointer rounded px-2 py-0.5 text-xs text-text-muted transition-colors hover:bg-surface-hover hover:text-text focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-40',
						btn.extraClass ?? ''
					]}
				>
					{btn.label}
				</button>
			{/each}
		</div>

		<div
			class="flex items-center rounded-md border border-border bg-bg p-0.5 text-[11px]"
			role="tablist"
			aria-label="Editor view"
		>
			<button
				type="button"
				role="tab"
				aria-selected={mode === 'write'}
				onclick={() => (mode = 'write')}
				class={[
					'cursor-pointer rounded px-2 py-0.5 transition-colors',
					mode === 'write' ? 'bg-accent font-medium text-white' : 'text-text-muted hover:text-text'
				]}
			>
				Write
			</button>
			<button
				type="button"
				role="tab"
				aria-selected={mode === 'preview'}
				onclick={() => {
					activeDialog = null;
					mode = 'preview';
				}}
				class={[
					'cursor-pointer rounded px-2 py-0.5 transition-colors',
					mode === 'preview'
						? 'bg-accent font-medium text-white'
						: 'text-text-muted hover:text-text'
				]}
			>
				Preview
			</button>
		</div>
	</div>

	{#if activeDialog}
		<MarkdownInsertDialog
			kind={activeDialog}
			bind:linkText
			bind:url={dialogUrl}
			error={dialogError}
			onsubmit={submitDialog}
			oncancel={() => (activeDialog = null)}
		/>
	{/if}

	{#if mode === 'write'}
		<textarea
			bind:this={textareaEl}
			bind:value
			{rows}
			{maxlength}
			{disabled}
			{placeholder}
			onselect={syncSelection}
			onclick={syncSelection}
			onkeyup={syncSelection}
			class={[
				'w-full resize-y bg-transparent px-3 py-2 text-text placeholder:text-text-muted/70 focus:outline-none',
				compact ? 'text-xs' : 'text-sm'
			]}></textarea>
	{:else}
		<div class="min-h-[4.5rem] px-3 py-2.5">
			{#if value.trim()}
				<NoteMarkdown content={value} {compact} />
			{:else}
				<p class="text-xs text-text-muted italic">Nothing to preview yet.</p>
			{/if}
		</div>
	{/if}
</div>
