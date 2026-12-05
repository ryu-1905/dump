<script lang="ts">
	import { buildPracticeHref } from '#lib/utils/practice-url';
	import type { MockExamQuestionReportItem } from '#lib/types/exam';

	type ReportFilter = 'all' | 'incorrect' | 'flagged' | 'unanswered';

	interface Props {
		examId: string;
		mockExamId: string;
		questions: readonly MockExamQuestionReportItem[];
		showVi: boolean;
	}

	let { examId, mockExamId, questions, showVi }: Props = $props();
	let activeFilter = $state<ReportFilter>('all');

	let counts = $derived.by(() => {
		let incorrect = 0;
		let flagged = 0;
		let unanswered = 0;
		for (const q of questions) {
			if (q.status === 'incorrect') incorrect += 1;
			else if (q.status === 'unanswered') unanswered += 1;
			if (q.isFlagged) flagged += 1;
		}
		return { all: questions.length, incorrect, flagged, unanswered };
	});

	let filters = $derived([
		{ id: 'all' as const, label: `All (${counts.all})` },
		{ id: 'incorrect' as const, label: `Wrong (${counts.incorrect})` },
		{ id: 'flagged' as const, label: `Flagged (${counts.flagged})` },
		{ id: 'unanswered' as const, label: `Unanswered (${counts.unanswered})` }
	]);

	let filteredQuestions = $derived.by<readonly MockExamQuestionReportItem[]>(() => {
		switch (activeFilter) {
			case 'incorrect':
				return questions.filter((q) => q.status === 'incorrect');
			case 'flagged':
				return questions.filter((q) => q.isFlagged);
			case 'unanswered':
				return questions.filter((q) => q.status === 'unanswered');
			case 'all':
				return questions;
		}
	});
</script>

<div class="rounded-xl border border-border bg-surface p-6">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<h2 class="text-sm font-semibold text-text">
			{showVi ? 'Chi tiết từng câu hỏi' : 'Question Review'}
		</h2>
		<div class="flex flex-wrap gap-1.5" role="group" aria-label="Filter report questions">
			{#each filters as f (f.id)}
				{@const selected = activeFilter === f.id}
				<button
					type="button"
					aria-pressed={selected}
					onclick={() => (activeFilter = f.id)}
					class={[
						'cursor-pointer rounded-lg border px-2.5 py-1 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none',
						selected
							? 'border-accent/40 bg-accent/15 text-accent'
							: 'border-border bg-bg text-text-muted hover:text-text'
					]}
				>
					{f.label}
				</button>
			{/each}
		</div>
	</div>

	{#if filteredQuestions.length === 0}
		<p class="mt-4 text-xs text-text-muted">No questions match this filter.</p>
	{:else}
		<div class="mt-4 divide-y divide-border rounded-lg border border-border bg-bg">
			{#each filteredQuestions as item (item.questionId)}
				{@const href = buildPracticeHref(examId, {
					mode: 'mock',
					id: mockExamId,
					q: item.questionIndex
				})}
				<div class="flex flex-wrap items-center justify-between gap-3 px-4 py-3 text-xs">
					<div class="flex min-w-0 items-center gap-3">
						<span class="font-mono font-semibold text-text-muted tabular-nums">#{item.order}</span>
						<span
							class={[
								'rounded px-2 py-0.5 font-medium',
								item.status === 'correct'
									? 'bg-emerald-500/15 text-emerald-300'
									: item.status === 'incorrect'
										? 'bg-red-500/15 text-red-300'
										: 'bg-surface text-text-muted'
							]}
						>
							{item.status === 'correct'
								? 'Correct'
								: item.status === 'incorrect'
									? 'Incorrect'
									: 'Unanswered'}
						</span>
						{#if item.isFlagged}
							<span class="text-amber-300" title="Marked for review">⚑</span>
						{/if}
						<span class="truncate text-text-muted">
							{showVi && item.topicName.vi ? item.topicName.vi : item.topicName.en}
						</span>
					</div>

					<div class="flex items-center gap-3">
						<span class="font-mono text-text-muted tabular-nums">
							{item.earnedPoints}/{item.maxPoints} pts
						</span>
						<!-- eslint-disable svelte/no-navigation-without-resolve -->
						<a
							{href}
							class="rounded-md border border-border bg-surface px-2.5 py-1 font-medium text-text hover:bg-surface-hover focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none"
						>
							Review
						</a>
						<!-- eslint-enable svelte/no-navigation-without-resolve -->
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>
