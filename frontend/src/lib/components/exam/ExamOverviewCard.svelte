<script lang="ts">
	import { goto } from '$app/navigation';
	import Button from '#lib/components/ui/Button.svelte';
	import ProgressBar from '#lib/components/ui/ProgressBar.svelte';
	import { buildPracticeHref } from '#lib/utils/practice-url';
	import type { ExamDetail } from '#lib/types/exam';

	interface Props {
		exam: ExamDetail;
		showVi: boolean;
		resetting: boolean;
		onrequestreset: () => void;
	}

	let { exam, showVi, resetting, onrequestreset }: Props = $props();

	let jumpInput = $state('');
	let jumpError = $state<string | null>(null);

	let maxQuestionIndex = $derived(
		Math.max(
			exam.totalQuestions,
			exam.questionTypes.reduce((sum, qt) => sum + qt.questionCount, 0),
			exam.lastQuestionIndex ?? 0
		)
	);
	let resumeIndex = $derived(
		exam.lastQuestionIndex && exam.lastQuestionIndex <= maxQuestionIndex
			? exam.lastQuestionIndex
			: 1
	);
	let completionPercent = $derived(
		exam.totalQuestions > 0 ? Math.round((exam.answeredCount / exam.totalQuestions) * 100) : 0
	);

	const handleJumpSubmit = async (event: SubmitEvent) => {
		event.preventDefault();
		const parsed = Number(jumpInput.trim() || NaN);
		if (!Number.isInteger(parsed) || parsed < 1 || parsed > maxQuestionIndex) {
			jumpError = `Enter a question number from 1 to ${maxQuestionIndex}.`;
			return;
		}
		jumpError = null;
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(buildPracticeHref(exam.id, { q: parsed }));
	};
</script>

<div class="rounded-xl border border-border bg-surface p-6">
	<div class="flex flex-wrap items-center gap-2">
		<span
			class="rounded-md border border-border bg-bg px-2.5 py-0.5 font-mono text-xs font-semibold text-text"
		>
			{exam.code}
		</span>
		<span class="text-xs text-text-muted">{exam.vendor}</span>
		<span class="text-xs text-text-muted">· Updated {exam.updatedAt}</span>
	</div>

	<h1 class="mt-3 text-xl font-bold tracking-tight text-text sm:text-2xl">{exam.title}</h1>
	<p class="mt-2 text-sm leading-relaxed text-text-muted">{exam.description.en}</p>
	{#if showVi && exam.description.vi}
		<p class="mt-1.5 text-sm leading-relaxed text-accent/90">{exam.description.vi}</p>
	{/if}

	<div class="mt-5 grid grid-cols-2 gap-3">
		<div class="rounded-lg border border-border bg-bg p-3.5">
			<p class="text-xs text-text-muted">Total Questions</p>
			<p class="mt-1 text-lg font-semibold text-text tabular-nums">{exam.totalQuestions}</p>
		</div>
		<div class="rounded-lg border border-border bg-bg p-3.5">
			<div class="flex items-baseline justify-between gap-2">
				<p class="text-xs text-text-muted">Completed</p>
				<span class="text-xs font-medium text-text-muted tabular-nums">{completionPercent}%</span>
			</div>
			<p class="mt-1 text-lg font-semibold text-text tabular-nums">
				{exam.answeredCount} / {exam.totalQuestions}
			</p>
			<ProgressBar
				value={completionPercent}
				label="Exam completion"
				trackClass="bg-surface"
				class="mt-2"
			/>
		</div>
	</div>

	<div class="mt-6 flex flex-wrap items-center justify-between gap-3">
		<div class="flex flex-wrap items-center gap-3">
			{#if resumeIndex > 1}
				<Button
					href={buildPracticeHref(exam.id, { q: resumeIndex })}
					variant="primary"
					class="px-5 py-2.5 text-sm"
				>
					Continue from #{resumeIndex}
				</Button>
				<Button
					href={buildPracticeHref(exam.id, { q: 1 })}
					variant="secondary"
					class="px-4 py-2.5 text-sm"
				>
					Start from #1
				</Button>
			{:else}
				<Button
					href={buildPracticeHref(exam.id, { q: 1 })}
					variant="primary"
					class="px-5 py-2.5 text-sm"
				>
					Start Practice
				</Button>
			{/if}

			{#if exam.answeredCount > 0 || exam.lastQuestionIndex !== null}
				<Button
					variant="danger"
					disabled={resetting}
					onclick={onrequestreset}
					class="px-4 py-2.5 text-sm"
				>
					{resetting ? 'Resetting...' : 'Reset progress'}
				</Button>
			{/if}
		</div>

		<form onsubmit={handleJumpSubmit} class="flex items-center gap-1.5">
			<input
				type="text"
				inputmode="numeric"
				bind:value={jumpInput}
				oninput={() => (jumpError = null)}
				placeholder={`Jump to # (1-${maxQuestionIndex})`}
				aria-label="Jump to question number"
				aria-invalid={Boolean(jumpError)}
				aria-describedby={jumpError ? 'jump-error' : undefined}
				class="w-44 rounded-lg border border-border bg-bg px-3 py-2 text-xs text-text placeholder:text-text-muted focus:border-accent focus:outline-none focus-visible:ring-2 focus-visible:ring-accent/60"
			/>
			<Button type="submit" variant="secondary" ariaLabel="Jump to question" class="px-3 py-2">
				→
			</Button>
		</form>
	</div>
	{#if jumpError}
		<p id="jump-error" class="mt-2 text-xs text-red-400">{jumpError}</p>
	{/if}
</div>
