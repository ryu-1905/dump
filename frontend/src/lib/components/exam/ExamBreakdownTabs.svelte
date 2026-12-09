<script lang="ts">
	import Button from '#lib/components/ui/Button.svelte';
	import { buildPracticeHref } from '#lib/utils/practice-url';
	import { QUESTION_TYPE_LABELS } from '#lib/utils/practice-answers';
	import type { ExamDetail } from '#lib/types/exam';

	type BreakdownTab = 'topics' | 'types' | 'case_studies' | 'series' | 'mock_exams';

	interface BreakdownRow {
		readonly key: string;
		readonly title: string;
		readonly subtitleVi?: string;
		readonly meta: string;
		readonly questionCount: number;
		readonly href: string;
		readonly isContinue: boolean;
	}

	interface Props {
		exam: ExamDetail;
		showVi: boolean;
	}

	let { exam, showVi }: Props = $props();
	let activeTab = $state<BreakdownTab>('topics');

	const calcShare = (count: number, total: number): number =>
		total > 0 ? Math.round((count / total) * 100) : 0;

	let caseStudySummary = $derived.by(() => {
		const list = exam.caseStudies;
		return {
			total: list.reduce((acc, cs) => acc + cs.questionCount, 0),
			answered: list.reduce((acc, cs) => acc + (cs.answeredCount ?? 0), 0),
			firstStart: list[0]?.startQuestionIndex ?? 1,
			continueQ: list.find((cs) => cs.continueQuestionIndex)?.continueQuestionIndex ?? null
		};
	});

	let seriesSummary = $derived.by(() => {
		const list = exam.questionSeries;
		return {
			total: list.reduce((acc, s) => acc + s.questionCount, 0),
			answered: list.reduce((acc, s) => acc + (s.answeredCount ?? 0), 0),
			firstStart: list[0]?.startQuestionIndex ?? 1,
			continueQ: list.find((s) => s.continueQuestionIndex)?.continueQuestionIndex ?? null
		};
	});

	let tabs = $derived<
		readonly { readonly id: BreakdownTab; readonly label: string; readonly count: number }[]
	>([
		{ id: 'topics', label: 'Topics', count: exam.topics.length },
		{ id: 'types', label: 'Question Types', count: exam.questionTypes.length },
		...(exam.caseStudies.length > 0
			? [{ id: 'case_studies' as const, label: 'Case Studies', count: exam.caseStudies.length }]
			: []),
		...(exam.questionSeries.length > 0
			? [{ id: 'series' as const, label: 'Yes/No Series', count: exam.questionSeries.length }]
			: []),
		{ id: 'mock_exams', label: 'Mock Exams', count: exam.mockExams.length }
	]);

	let activeRows = $derived.by<readonly BreakdownRow[]>(() => {
		const total = exam.totalQuestions;
		switch (activeTab) {
			case 'topics':
				return exam.topics.map((t, i) => ({
					key: t.id,
					title: `${i + 1}. ${t.name.en}`,
					subtitleVi: t.name.vi,
					meta: `${t.answeredCount ?? 0}/${t.questionCount} answered · ${calcShare(t.questionCount, total)}% of exam`,
					questionCount: t.questionCount,
					href: buildPracticeHref(exam.id, {
						mode: 'topic',
						id: t.id,
						q: t.continueQuestionIndex ?? t.startQuestionIndex ?? 1
					}),
					isContinue: Boolean(t.continueQuestionIndex)
				}));
			case 'types':
				return exam.questionTypes.map((qt) => ({
					key: qt.questionType,
					title: QUESTION_TYPE_LABELS[qt.questionType],
					meta:
						qt.questionType === 'simulation'
							? 'Unscored lab guide · Excluded from exam progress'
							: `${qt.answeredCount ?? 0}/${qt.questionCount} answered · ${calcShare(qt.questionCount, total)}% of exam`,
					questionCount: qt.questionCount,
					href: buildPracticeHref(exam.id, {
						mode: 'question_type',
						id: qt.questionType,
						q: qt.continueQuestionIndex ?? qt.startQuestionIndex ?? 1
					}),
					isContinue: Boolean(qt.continueQuestionIndex)
				}));
			case 'case_studies':
				return exam.caseStudies.map((cs, i) => ({
					key: cs.id,
					title: `${i + 1}. ${cs.title.en}`,
					subtitleVi: cs.title.vi,
					meta: `${cs.answeredCount ?? 0}/${cs.questionCount} answered · ${calcShare(cs.questionCount, total)}% of exam`,
					questionCount: cs.questionCount,
					href: buildPracticeHref(exam.id, {
						mode: 'case_study',
						id: cs.id,
						q: cs.continueQuestionIndex ?? cs.startQuestionIndex ?? 1
					}),
					isContinue: Boolean(cs.continueQuestionIndex)
				}));
			case 'series':
				return exam.questionSeries.map((s) => ({
					key: s.id,
					title: s.title.en,
					subtitleVi: s.title.vi,
					meta: `${s.answeredCount ?? 0}/${s.questionCount} answered · ${calcShare(s.questionCount, total)}% of exam`,
					questionCount: s.questionCount,
					href: buildPracticeHref(exam.id, {
						mode: 'series',
						id: s.id,
						q: s.continueQuestionIndex ?? s.startQuestionIndex ?? 1
					}),
					isContinue: Boolean(s.continueQuestionIndex)
				}));
			case 'mock_exams':
				return exam.mockExams.map((me, i) => ({
					key: me.id,
					title: `${i + 1}. ${me.title.en}`,
					subtitleVi: me.title.vi,
					meta: `${me.answeredCount ?? 0}/${me.questionCount} answered · ${me.durationMinutes} min · Pass ${me.passingScore}/1000`,
					questionCount: me.questionCount,
					href: buildPracticeHref(exam.id, {
						mode: 'mock',
						id: me.id,
						q: me.continueQuestionIndex ?? me.startQuestionIndex ?? 1
					}),
					isContinue: Boolean(me.continueQuestionIndex)
				}));
		}
	});
</script>

<div class="rounded-xl border border-border bg-surface p-6">
	<div
		role="tablist"
		aria-label="Exam question breakdown"
		class="inline-flex flex-wrap gap-1 rounded-lg border border-border bg-bg p-1 text-xs"
	>
		{#each tabs as tab (tab.id)}
			<button
				type="button"
				role="tab"
				id={`tab-${tab.id}`}
				aria-selected={activeTab === tab.id}
				aria-controls={`panel-${tab.id}`}
				onclick={() => (activeTab = tab.id)}
				class={[
					'cursor-pointer rounded-md px-3 py-1.5 font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none',
					activeTab === tab.id ? 'bg-accent text-white' : 'text-text-muted hover:text-text'
				]}
			>
				{tab.label} ({tab.count})
			</button>
		{/each}
	</div>

	<div role="tabpanel" id={`panel-${activeTab}`} aria-labelledby={`tab-${activeTab}`}>
		{#if activeTab === 'case_studies' && caseStudySummary.total > 0}
			{@const isContinueAny = Boolean(caseStudySummary.continueQ)}
			<div class="mt-4 flex flex-wrap items-center justify-between gap-2 text-xs">
				<span class="text-text-muted tabular-nums">
					{caseStudySummary.answered}/{caseStudySummary.total} answered across {exam.caseStudies
						.length} case studies
				</span>
				<Button
					href={buildPracticeHref(exam.id, {
						mode: 'case_study',
						q: caseStudySummary.continueQ ?? caseStudySummary.firstStart
					})}
					variant={isContinueAny ? 'primary' : 'secondary'}
					size="sm"
				>
					{isContinueAny
						? `Continue All Case Studies (#${caseStudySummary.continueQ})`
						: `Practice All (${caseStudySummary.total})`}
				</Button>
			</div>
		{:else if activeTab === 'series' && seriesSummary.total > 0}
			{@const isContinueAny = Boolean(seriesSummary.continueQ)}
			<div class="mt-4 flex flex-wrap items-center justify-between gap-2 text-xs">
				<span class="text-text-muted tabular-nums">
					{seriesSummary.answered}/{seriesSummary.total} answered across {exam.questionSeries
						.length} series
				</span>
				<Button
					href={buildPracticeHref(exam.id, {
						mode: 'series',
						q: seriesSummary.continueQ ?? seriesSummary.firstStart
					})}
					variant={isContinueAny ? 'primary' : 'secondary'}
					size="sm"
				>
					{isContinueAny
						? `Continue All Series (#${seriesSummary.continueQ})`
						: `Practice All (${seriesSummary.total})`}
				</Button>
			</div>
		{/if}

		{#if activeRows.length === 0}
			<div
				class="mt-4 rounded-lg border border-border bg-bg px-4 py-8 text-center text-xs text-text-muted"
			>
				No items available in this section yet.
			</div>
		{:else}
			<div class="mt-4 divide-y divide-border rounded-lg border border-border bg-bg">
				{#each activeRows as row (row.key)}
					<div class="flex flex-col justify-between gap-3 px-4 py-3.5 sm:flex-row sm:items-center">
						<div class="min-w-0">
							<p class="truncate text-sm font-medium text-text">{row.title}</p>
							{#if showVi && row.subtitleVi}
								<p class="mt-0.5 truncate text-xs text-accent/90">{row.subtitleVi}</p>
							{/if}
							<p class="mt-0.5 text-xs text-text-muted tabular-nums">{row.meta}</p>
						</div>
						<div class="flex shrink-0 items-center gap-2.5">
							<span
								class="rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-text-muted tabular-nums"
							>
								{row.questionCount} questions
							</span>
							<Button href={row.href} variant={row.isContinue ? 'primary' : 'surface'} size="sm">
								{row.isContinue ? 'Continue' : 'Start'}
							</Button>
						</div>
					</div>
				{/each}
			</div>
		{/if}
	</div>
</div>
