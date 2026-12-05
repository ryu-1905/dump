<script lang="ts">
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import type { DragDropItem, DragDropTarget } from '#lib/types/exam';

	interface Props {
		target: DragDropTarget;
		index: number;
		totalTargets: number;
		isSequence: boolean;
		placedItem: DragDropItem | null;
		expectedItem: DragDropItem | null;
		isCorrect: boolean;
		isWrong: boolean;
		hasActivePool: boolean;
		isDragOver: boolean;
		disabled: boolean;
		showVi: boolean;
		onplace: () => void;
		onclear: () => void;
		onmove: (delta: -1 | 1) => void;
		ondragoverchange: (over: boolean) => void;
		ondropitem: (rawPoolId: string) => void;
	}

	let {
		target,
		index,
		totalTargets,
		isSequence,
		placedItem,
		expectedItem,
		isCorrect,
		isWrong,
		hasActivePool,
		isDragOver,
		disabled,
		showVi,
		onplace,
		onclear,
		onmove,
		ondragoverchange,
		ondropitem
	}: Props = $props();
</script>

<div
	role="region"
	aria-label={`Target slot ${index + 1}`}
	ondragover={(e) => {
		if (disabled) return;
		e.preventDefault();
		ondragoverchange(true);
	}}
	ondragleave={() => ondragoverchange(false)}
	ondrop={(e) => {
		e.preventDefault();
		ondragoverchange(false);
		const raw = e.dataTransfer?.getData('text/plain') ?? '';
		ondropitem(raw);
	}}
	class={[
		'rounded-lg border p-3 transition-colors',
		isCorrect
			? 'border-emerald-500/60 bg-emerald-500/10'
			: isWrong
				? 'border-red-500/60 bg-red-500/10'
				: isDragOver || hasActivePool
					? 'border-accent/60 bg-accent/5'
					: 'border-border bg-bg'
	]}
>
	<div class="flex items-start justify-between gap-2">
		<div class="flex min-w-0 flex-1 items-start gap-2">
			<span
				class="mt-0.5 rounded bg-surface px-1.5 py-0.5 text-[11px] font-semibold text-text-muted"
			>
				#{index + 1}
			</span>
			<div class="min-w-0 flex-1 space-y-0.5">
				<RichHtml html={target.label.en} inline class="text-xs font-medium text-text" />
				{#if showVi && target.label.vi && target.label.vi !== target.label.en}
					<RichHtml html={target.label.vi} inline class="block text-xs text-accent/90" />
				{/if}
			</div>
		</div>

		{#if isSequence}
			<div class="flex shrink-0 items-center gap-1">
				<button
					type="button"
					disabled={disabled || index === 0}
					onclick={() => onmove(-1)}
					aria-label={`Move slot ${index + 1} up`}
					title="Move up"
					class="cursor-pointer rounded border border-border bg-surface px-1.5 py-0.5 text-[11px] text-text-muted hover:text-text disabled:cursor-not-allowed disabled:opacity-30"
				>
					▲
				</button>
				<button
					type="button"
					disabled={disabled || index === totalTargets - 1}
					onclick={() => onmove(1)}
					aria-label={`Move slot ${index + 1} down`}
					title="Move down"
					class="cursor-pointer rounded border border-border bg-surface px-1.5 py-0.5 text-[11px] text-text-muted hover:text-text disabled:cursor-not-allowed disabled:opacity-30"
				>
					▼
				</button>
			</div>
		{/if}
	</div>

	<div class="mt-2 flex items-center justify-between gap-2">
		<button
			type="button"
			{disabled}
			onclick={onplace}
			class="min-w-0 flex-1 cursor-pointer rounded-md border border-dashed border-border bg-surface/60 px-2.5 py-2 text-left transition-colors hover:border-accent/50 focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none disabled:cursor-default"
		>
			{#if placedItem}
				<RichHtml html={placedItem.text.en} inline class="text-xs text-text" />
				{#if showVi && placedItem.text.vi && placedItem.text.vi !== placedItem.text.en}
					<RichHtml html={placedItem.text.vi} inline class="mt-0.5 block text-xs text-accent/90" />
				{/if}
			{:else}
				<span class="text-xs text-text-muted italic">
					{hasActivePool
						? 'Click here to place selected item'
						: 'Drop item here or select from left'}
				</span>
			{/if}
		</button>

		{#if placedItem && !disabled}
			<button
				type="button"
				onclick={onclear}
				aria-label={`Remove item from slot ${index + 1}`}
				title="Remove"
				class="shrink-0 cursor-pointer rounded border border-border bg-surface px-2 py-1 text-xs text-text-muted hover:text-red-300"
			>
				✕
			</button>
		{/if}
	</div>

	{#if isWrong && expectedItem}
		<div class="mt-1.5 flex flex-wrap items-baseline gap-1 text-xs text-emerald-300">
			<span class="font-medium">Expected:</span>
			<RichHtml html={expectedItem.text.en} inline class="text-xs text-emerald-300" />
			{#if showVi && expectedItem.text.vi && expectedItem.text.vi !== expectedItem.text.en}
				<span class="text-emerald-300/80">
					(<RichHtml html={expectedItem.text.vi} inline class="text-xs" />)
				</span>
			{/if}
		</div>
	{/if}
</div>
