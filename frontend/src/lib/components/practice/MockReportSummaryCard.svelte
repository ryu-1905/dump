<script lang="ts">
	import ProgressBar from '#lib/components/ui/ProgressBar.svelte';
	import { formatDuration } from '#lib/utils/format';
	import type { MockExamReport } from '#lib/types/exam';

	interface Props {
		report: MockExamReport;
		elapsedSeconds: number | null;
		showVi: boolean;
	}

	let { report, elapsedSeconds, showVi }: Props = $props();

	let passPctThreshold = $derived(Math.round((report.passingScore / 1000) * 100));
	let warnPctThreshold = $derived(Math.max(0, passPctThreshold - 20));
</script>

<div class="rounded-xl border border-border bg-surface p-6">
	<div class="flex flex-wrap items-start justify-between gap-4">
		<div>
			<span class="font-mono text-xs text-text-muted">{report.examCode}</span>
			<h1 class="mt-0.5 text-lg font-bold text-text">
				{showVi && report.title.vi ? report.title.vi : report.title.en}
			</h1>
			<p class="mt-1 text-xs text-text-muted">
				{report.totalQuestions} questions · {report.totalMaxPoints} max points · Pass threshold:
				{report.passingScore}/1000
			</p>
		</div>

		<div
			class={[
				'rounded-lg border px-4 py-2 text-center',
				report.passed
					? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
					: 'border-red-500/40 bg-red-500/15 text-red-300'
			]}
		>
			<p class="text-[11px] font-medium uppercase">
				{report.passed ? (showVi ? 'Đạt' : 'Passed') : showVi ? 'Chưa đạt' : 'Failed'}
			</p>
			<p class="text-xl font-bold tabular-nums">{report.scaledScore} / 1000</p>
		</div>
	</div>

	<div class="mt-5 grid grid-cols-2 gap-3 sm:grid-cols-4">
		<div class="rounded-lg border border-border bg-bg p-3">
			<p class="text-[11px] text-text-muted">Accuracy</p>
			<p class="mt-1 text-base font-semibold text-text tabular-nums">
				{report.percentage.toFixed(1)}%
			</p>
		</div>
		<div class="rounded-lg border border-border bg-bg p-3">
			<p class="text-[11px] text-text-muted">Points</p>
			<p class="mt-1 text-base font-semibold text-text tabular-nums">
				{report.earnedPoints} / {report.totalMaxPoints}
			</p>
		</div>
		<div class="rounded-lg border border-border bg-bg p-3">
			<p class="text-[11px] text-text-muted">Time Spent</p>
			<p class="mt-1 text-base font-semibold text-text tabular-nums">
				{elapsedSeconds !== null ? formatDuration(elapsedSeconds) : '—'} /
				{formatDuration(report.durationMinutes * 60)}
			</p>
		</div>
		<div class="rounded-lg border border-border bg-bg p-3">
			<p class="text-[11px] text-text-muted">To Pass</p>
			<p class="mt-1 text-base font-semibold text-text tabular-nums">
				{#if report.passed}
					0 pts
				{:else}
					+{report.pointsNeededToPass} pts ({report.questionsNeededToPass}q)
				{/if}
			</p>
		</div>
	</div>

	<div class="mt-6 space-y-3">
		<h2 class="text-xs font-semibold tracking-wide text-text-muted uppercase">
			{showVi ? 'Điểm theo chủ đề' : 'Topic Breakdown'}
		</h2>
		<div class="space-y-2.5">
			{#each report.topics as topic (topic.id)}
				<div>
					<div class="mb-1 flex flex-wrap items-center justify-between gap-2 text-xs">
						<span class="font-medium text-text">
							{showVi && topic.name.vi ? topic.name.vi : topic.name.en}
						</span>
						<span class="text-text-muted tabular-nums">
							{topic.percentage.toFixed(1)}% ({topic.earnedPoints}/{topic.maxPoints} pts ·
							{topic.correctCount}/{topic.questionCount} correct)
						</span>
					</div>
					<ProgressBar
						value={topic.percentage}
						label={topic.name.en}
						barClass={topic.percentage >= passPctThreshold
							? 'bg-emerald-500'
							: topic.percentage >= warnPctThreshold
								? 'bg-amber-500'
								: 'bg-red-500'}
						heightClass="h-2"
					/>
				</div>
			{/each}
		</div>
	</div>
</div>
