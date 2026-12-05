<script lang="ts">
	import { createOverlayGuard, trapTabKey } from '#lib/utils/focus-trap';
	import type { QuestionFilter, QuestionNavItem } from '#lib/types/exam';

	interface Props {
		navItems: readonly QuestionNavItem[];
		currentIndex: number;
		totalInScope: number;
		totalExamQuestions: number;
		filter: QuestionFilter;
		flaggedCount: number;
		onclose: () => void;
		onselect: (index: number) => void;
		onfilter: (next: QuestionFilter) => void;
		onopenall: (index: number) => void;
	}

	let {
		navItems,
		currentIndex,
		totalInScope,
		totalExamQuestions,
		filter,
		flaggedCount,
		onclose,
		onselect,
		onfilter,
		onopenall
	}: Props = $props();

	let navSearch = $state('');
	let drawerEl: HTMLDivElement | null = null;
	let overlayGuard: ReturnType<typeof createOverlayGuard> | null = null;

	let navSearchTrimmed = $derived(navSearch.trim());
	let navSearchNumber = $derived.by(() => {
		if (!/^\d+$/.test(navSearchTrimmed)) return null;
		const parsed = Number(navSearchTrimmed);
		return Number.isInteger(parsed) && parsed >= 1 ? parsed : null;
	});

	let searchResult = $derived.by(() => {
		if (!navSearchTrimmed) {
			return { items: navItems, hasExact: navSearchNumber !== null };
		}
		const exact: QuestionNavItem[] = [];
		const partial: QuestionNavItem[] = [];
		let hasExact = false;
		for (const item of navItems) {
			if (item.index === navSearchNumber) hasExact = true;
			const s = String(item.index);
			if (s === navSearchTrimmed) exact.push(item);
			else if (s.includes(navSearchTrimmed)) partial.push(item);
		}
		return { items: [...exact, ...partial], hasExact };
	});

	let canOpenSearchInAll = $derived(
		navSearchNumber !== null &&
			navSearchNumber >= 1 &&
			navSearchNumber <= totalExamQuestions &&
			!searchResult.hasExact
	);

	let filterOptions = $derived([
		{ id: 'all' as const, label: 'All', activeClass: 'bg-accent text-white' },
		{
			id: 'flagged' as const,
			label: `Flag (${flaggedCount})`,
			activeClass: 'bg-amber-500 text-bg'
		},
		{ id: 'wrong' as const, label: 'Wrong', activeClass: 'bg-red-500 text-white' }
	]);

	const attachDrawer = (el: HTMLDivElement) => {
		const guard = createOverlayGuard();
		drawerEl = el;
		overlayGuard = guard;
		const prevFocused =
			document.activeElement instanceof HTMLElement ? document.activeElement : null;
		const prevOverflow = document.body.style.overflow;
		document.body.style.overflow = 'hidden';

		return () => {
			if (drawerEl === el) drawerEl = null;
			guard.release();
			if (overlayGuard === guard) overlayGuard = null;
			document.body.style.overflow = prevOverflow;
			prevFocused?.focus();
		};
	};

	const handleSearchSubmit = (event: SubmitEvent) => {
		event.preventDefault();
		if (navSearchNumber !== null) {
			const exact = navItems.find((item) => item.index === navSearchNumber);
			if (exact) {
				onclose();
				onselect(exact.index);
				return;
			}
			if (canOpenSearchInAll) {
				onclose();
				onopenall(navSearchNumber);
				return;
			}
		}
		if (searchResult.items.length === 1) {
			onclose();
			onselect(searchResult.items[0].index);
		}
	};
</script>

<svelte:window
	onkeydown={(e: KeyboardEvent) => {
		if (!overlayGuard?.isTop()) return;
		if (e.key === 'Escape') {
			e.preventDefault();
			onclose();
			return;
		}
		trapTabKey(e, drawerEl);
	}}
/>

<div role="presentation" onclick={onclose} class="fixed inset-0 z-40 bg-black/50"></div>
<div
	{@attach attachDrawer}
	role="dialog"
	aria-modal="true"
	aria-label="Question navigator"
	class="fixed top-0 right-0 z-50 flex h-full w-80 max-w-[90vw] flex-col gap-4 border-l border-border bg-surface p-5 shadow-2xl"
>
	<div class="flex items-center justify-between border-b border-border pb-3">
		<h2 class="text-xs font-semibold tracking-wide text-text uppercase">
			Questions ({totalInScope})
		</h2>
		<button
			type="button"
			onclick={onclose}
			class="cursor-pointer rounded-md border border-border bg-bg px-2 py-1 text-xs text-text-muted hover:text-text focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none"
			aria-label="Close navigator"
		>
			✕
		</button>
	</div>

	<form onsubmit={handleSearchSubmit} class="relative">
		<input
			{@attach (el: HTMLInputElement) => el.focus()}
			type="text"
			inputmode="numeric"
			bind:value={navSearch}
			placeholder="Find # (e.g. 15)..."
			aria-label="Search question number"
			class="w-full rounded-lg border border-border bg-bg py-1.5 pr-7 pl-2.5 text-xs text-text placeholder:text-text-muted focus:border-accent focus:outline-none"
		/>
		{#if navSearch}
			<button
				type="button"
				onclick={() => (navSearch = '')}
				aria-label="Clear question search"
				class="absolute top-1/2 right-2 -translate-y-1/2 cursor-pointer text-[11px] text-text-muted hover:text-text"
			>
				✕
			</button>
		{/if}
	</form>

	<div
		class="grid grid-cols-3 gap-1 rounded-lg border border-border bg-bg p-1 text-[11px]"
		role="group"
		aria-label="Filter navigator"
	>
		{#each filterOptions as opt (opt.id)}
			<button
				type="button"
				aria-pressed={filter === opt.id}
				onclick={() => onfilter(opt.id)}
				class={[
					'cursor-pointer rounded px-2 py-1 font-medium transition-colors',
					filter === opt.id ? opt.activeClass : 'text-text-muted hover:text-text'
				]}
			>
				{opt.label}
			</button>
		{/each}
	</div>

	{#if canOpenSearchInAll && navSearchNumber !== null}
		<button
			type="button"
			onclick={() => {
				onclose();
				onopenall(navSearchNumber);
			}}
			class="cursor-pointer rounded-lg border border-accent/40 bg-accent/10 px-3 py-2 text-left text-xs font-medium text-accent transition-colors hover:bg-accent/20"
		>
			#{navSearchNumber} is outside current filter — Open #{navSearchNumber} in All →
		</button>
	{/if}

	{#if searchResult.items.length === 0}
		<p class="py-6 text-center text-xs text-text-muted">
			No matching question numbers in this view.
		</p>
	{:else}
		<div class="grid flex-1 grid-cols-5 content-start gap-1.5 overflow-y-auto pr-1">
			{#each searchResult.items as item (item.index)}
				{@const isCurrent = item.index === currentIndex}
				<button
					type="button"
					aria-current={isCurrent ? 'page' : undefined}
					aria-label={`Question ${item.index}, ${item.status}${item.isFlagged ? ', flagged' : ''}`}
					onclick={() => {
						onclose();
						onselect(item.index);
					}}
					class={[
						'relative flex h-9 cursor-pointer items-center justify-center rounded-md border text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none',
						navSearchNumber === item.index && !isCurrent ? 'ring-2 ring-accent/70' : '',
						isCurrent
							? 'border-accent bg-accent text-white'
							: item.status === 'correct'
								? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
								: item.status === 'incorrect'
									? 'border-red-500/40 bg-red-500/15 text-red-300'
									: 'border-border bg-bg text-text-muted hover:bg-surface-hover hover:text-text'
					]}
				>
					{item.index}
					{#if item.isFlagged}
						<span
							class="absolute -top-1 -right-1 h-2 w-2 rounded-full bg-amber-400"
							title="Marked for review"
						></span>
					{/if}
				</button>
			{/each}
		</div>
	{/if}
</div>
