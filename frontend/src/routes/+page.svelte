<script lang="ts">
	import { untrack } from 'svelte';
	import { listExams } from '#lib/api/exams';
	import ExamCard from '#lib/components/ExamCard.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ErrorCard from '#lib/components/ui/ErrorCard.svelte';
	import type { ExamProgressStatus, ExamSummary } from '#lib/types/exam';

	type FilterOption = 'all' | ExamProgressStatus;

	const PAGE_SIZE = 6;
	const SKELETON_ITEMS = [1, 2, 3, 4, 5, 6] as const;
	const FILTERS = [
		{ value: 'all', label: 'All' },
		{ value: 'in_progress', label: 'In progress' },
		{ value: 'not_started', label: 'Not started' },
		{ value: 'completed', label: 'Completed' }
	] as const;

	let exams = $state.raw<readonly ExamSummary[]>([]);
	let total = $state(0);
	let page = $state(1);
	let totalPages = $state(1);
	let loading = $state(true);
	let loadingMore = $state(false);
	let initialError = $state<string | null>(null);
	let loadMoreError = $state<string | null>(null);
	let search = $state('');
	let activeFilter = $state<FilterOption>('all');
	let sentinelEl = $state<HTMLElement | null>(null);

	let hasMore = $derived(page < totalPages);
	let hasActiveFilters = $derived(search.trim().length > 0 || activeFilter !== 'all');
	let searchTimer: ReturnType<typeof setTimeout> | undefined;
	let activeController: AbortController | null = null;
	let requestToken = 0;

	const maybeAutoLoadNext = () => {
		if (!sentinelEl || !hasMore || loading || loadingMore || initialError || loadMoreError) return;
		const rect = sentinelEl.getBoundingClientRect();
		if (rect.top <= window.innerHeight + 200) {
			void loadExams(page + 1, true);
		}
	};

	const loadExams = async (targetPage: number, append = false) => {
		if (append && (loadingMore || loading)) return;

		activeController?.abort();
		const controller = new AbortController();
		activeController = controller;
		const token = ++requestToken;

		if (append) {
			loadingMore = true;
			loadMoreError = null;
		} else {
			loading = true;
			loadingMore = false;
			initialError = null;
			loadMoreError = null;
		}

		try {
			const res = await listExams(
				{
					page: targetPage,
					limit: PAGE_SIZE,
					q: search,
					status: activeFilter
				},
				controller.signal
			);
			if (token !== requestToken) return;

			if (append) {
				const seen = new Set(exams.map((item) => item.id));
				const nextItems = res.items.filter((item) => !seen.has(item.id));
				exams = [...exams, ...nextItems];
			} else {
				exams = res.items;
			}

			total = res.total;
			page = res.page;
			totalPages = res.totalPages;
		} catch (err) {
			if (token !== requestToken || controller.signal.aborted) return;
			const msg = err instanceof Error ? err.message : 'Failed to load exams';
			if (append) {
				loadMoreError = msg;
			} else {
				exams = [];
				initialError = msg;
			}
		} finally {
			if (token === requestToken) {
				loading = false;
				loadingMore = false;
				queueMicrotask(maybeAutoLoadNext);
			}
		}
	};

	const handleSearchInput = () => {
		clearTimeout(searchTimer);
		searchTimer = setTimeout(() => {
			void loadExams(1, false);
		}, 300);
	};

	const selectFilter = (value: FilterOption) => {
		if (activeFilter === value) return;
		clearTimeout(searchTimer);
		activeFilter = value;
		void loadExams(1, false);
	};

	const resetFilters = () => {
		clearTimeout(searchTimer);
		search = '';
		activeFilter = 'all';
		void loadExams(1, false);
	};

	const observeMore = (target: HTMLElement) => {
		sentinelEl = target;
		const observer = new IntersectionObserver(
			(entries) => {
				if (entries.some((entry) => entry.isIntersecting)) {
					maybeAutoLoadNext();
				}
			},
			{ rootMargin: '200px' }
		);

		observer.observe(target);
		return () => {
			observer.disconnect();
			if (sentinelEl === target) sentinelEl = null;
		};
	};

	$effect(() => {
		untrack(() => {
			void loadExams(1, false);
		});
		return () => {
			clearTimeout(searchTimer);
			activeController?.abort();
		};
	});
</script>

<section class="space-y-6">
	<div class="flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
		<div>
			<h1 class="text-2xl font-bold tracking-tight text-text">Exam Dumps</h1>
			<p class="mt-1 text-sm text-text-muted">
				Select an exam set to review your progress or start practicing.
			</p>
		</div>
		{#if !loading && !initialError}
			<p class="text-xs text-text-muted">
				Showing <span class="font-medium text-text">{exams.length}</span> of
				<span class="font-medium text-text">{total}</span> exams
			</p>
		{/if}
	</div>

	<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
		<div class="relative w-full sm:max-w-xs">
			<svg
				aria-hidden="true"
				viewBox="0 0 16 16"
				fill="currentColor"
				class="pointer-events-none absolute top-1/2 left-3 h-3.5 w-3.5 -translate-y-1/2 text-text-muted"
			>
				<path
					d="M10.68 11.74a6 6 0 0 1-7.922-8.982 6 6 0 0 1 8.982 7.922l3.04 3.04a.749.749 0 0 1-.326 1.275.749.749 0 0 1-.734-.215ZM11.5 7a4.499 4.499 0 1 0-8.997 0A4.499 4.499 0 0 0 11.5 7Z"
				/>
			</svg>
			<input
				type="search"
				bind:value={search}
				oninput={handleSearchInput}
				placeholder="Search by code, title, vendor..."
				aria-label="Search exams"
				class="min-h-11 w-full rounded-lg border border-border bg-surface py-2 pr-3.5 pl-9 text-sm text-text placeholder:text-text-muted focus:border-accent focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/40 sm:min-h-9"
			/>
		</div>

		<div class="flex flex-wrap items-center gap-2" role="group" aria-label="Filter by status">
			{#each FILTERS as filter (filter.value)}
				{@const selected = activeFilter === filter.value}
				<Button
					variant={selected ? 'accent' : 'surface'}
					ariaPressed={selected}
					onclick={() => selectFilter(filter.value)}
					class="min-h-11 sm:min-h-9"
				>
					{filter.label}
				</Button>
			{/each}
		</div>
	</div>

	{#if loading}
		<div
			aria-busy="true"
			aria-label="Loading exams"
			class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3"
		>
			{#each SKELETON_ITEMS as item (item)}
				<div class="h-48 animate-pulse rounded-xl border border-border bg-surface p-5"></div>
			{/each}
		</div>
	{:else if initialError}
		<ErrorCard title="Unable to load exam list" message={initialError} compact>
			<Button variant="secondary" onclick={() => void loadExams(1, false)}>Retry</Button>
		</ErrorCard>
	{:else if exams.length === 0}
		<div class="rounded-xl border border-border bg-surface p-10 text-center">
			<p class="text-sm font-medium text-text">No exams match your filter</p>
			<p class="mt-1 text-xs text-text-muted">Try clearing the search query or switching status.</p>
			{#if hasActiveFilters}
				<Button variant="secondary" onclick={resetFilters} class="mt-4">Clear filters</Button>
			{/if}
		</div>
	{:else}
		<div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
			{#each exams as exam (exam.id)}
				<ExamCard {exam} />
			{/each}
		</div>

		<div {@attach observeMore} class="flex items-center justify-center py-4">
			{#if loadingMore}
				<span class="text-xs text-text-muted">Loading more exams...</span>
			{:else if loadMoreError}
				<Button variant="surface" onclick={() => void loadExams(page + 1, true)}>
					Failed to load more — Retry
				</Button>
			{:else if !hasMore && exams.length > 0}
				<span class="text-xs text-text-muted">All {total} exams loaded</span>
			{/if}
		</div>
	{/if}
</section>
