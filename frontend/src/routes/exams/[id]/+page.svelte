<script lang="ts">
	import { untrack } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getExamOverview, resetExamProgress } from '#lib/api/exams';
	import ExamBreakdownTabs from '#lib/components/exam/ExamBreakdownTabs.svelte';
	import ExamOverviewCard from '#lib/components/exam/ExamOverviewCard.svelte';
	import BackLink from '#lib/components/ui/BackLink.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ConfirmModal from '#lib/components/ui/ConfirmModal.svelte';
	import ErrorCard from '#lib/components/ui/ErrorCard.svelte';
	import { headerState } from '#lib/state/header.svelte';
	import type { ExamDetail } from '#lib/types/exam';

	let examId = $derived(page.params.id ?? '');

	let exam = $state.raw<ExamDetail | null>(null);
	let loading = $state(true);
	let resetting = $state(false);
	let confirmResetOpen = $state(false);
	let error = $state<string | null>(null);
	let resetError = $state<string | null>(null);

	let activeController: AbortController | null = null;
	let requestToken = 0;

	const loadOverview = async (id: string) => {
		activeController?.abort();
		const controller = new AbortController();
		activeController = controller;
		const token = ++requestToken;

		loading = true;
		error = null;
		try {
			const detail = await getExamOverview(id, controller.signal);
			if (token !== requestToken) return;
			exam = detail;
			headerState.examCode = detail.code;
		} catch (err) {
			if (token !== requestToken || controller.signal.aborted) return;
			error = err instanceof Error ? err.message : 'Failed to load exam';
		} finally {
			if (token === requestToken) loading = false;
		}
	};

	const handleResetExam = async () => {
		const targetExamId = examId;
		if (!targetExamId || resetting) return;
		resetting = true;
		resetError = null;
		try {
			await resetExamProgress(targetExamId);
			confirmResetOpen = false;
			if (examId === targetExamId) {
				await loadOverview(targetExamId);
			}
		} catch (err) {
			resetError = err instanceof Error ? err.message : 'Failed to reset exam progress';
		} finally {
			resetting = false;
		}
	};

	$effect(() => {
		const id = examId;
		if (!id) return;
		untrack(() => {
			exam = null;
			confirmResetOpen = false;
			resetError = null;
			void loadOverview(id);
		});
		return () => {
			activeController?.abort();
			headerState.examCode = null;
		};
	});
</script>

<section class="space-y-6">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<BackLink href={resolve('/')} label="Back to exams" />
		{#if exam}
			<span class="text-xs text-text-muted tabular-nums">
				Answered: <strong class="font-medium text-text">{exam.answeredCount}</strong> / {exam.totalQuestions}
			</span>
		{/if}
	</div>

	{#if loading}
		<div class="space-y-6" aria-busy="true" aria-label="Loading exam overview">
			<div class="h-64 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
			<div class="h-72 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
		</div>
	{:else if error && !exam}
		<ErrorCard title="Unable to load exam" message={error}>
			<Button variant="primary" size="sm" onclick={() => examId && void loadOverview(examId)}>
				Retry
			</Button>
			<Button href={resolve('/')} variant="secondary" size="sm">Return Home</Button>
		</ErrorCard>
	{:else if exam}
		<div class="space-y-6">
			{#if error}
				<div
					role="alert"
					class="flex items-center justify-between gap-3 rounded-xl border border-red-500/30 bg-red-500/10 px-4 py-3 text-xs text-red-300"
				>
					<span>{error}</span>
					<button
						type="button"
						onclick={() => (error = null)}
						aria-label="Dismiss error"
						class="cursor-pointer rounded px-2 py-0.5 text-red-200 transition-colors hover:bg-red-500/20 focus-visible:ring-2 focus-visible:ring-red-400 focus-visible:outline-none"
					>
						✕
					</button>
				</div>
			{/if}

			<ExamOverviewCard
				{exam}
				showVi={headerState.showVi}
				{resetting}
				onrequestreset={() => {
					resetError = null;
					confirmResetOpen = true;
				}}
			/>
			<ExamBreakdownTabs {exam} showVi={headerState.showVi} />
		</div>
	{/if}
</section>

{#if confirmResetOpen}
	<ConfirmModal
		title="Reset exam progress?"
		message="This clears all submitted answers and your resume position for this exam. Your review flags will be preserved."
		confirmLabel="Reset progress"
		busy={resetting}
		error={resetError}
		oncancel={() => {
			resetError = null;
			confirmResetOpen = false;
		}}
		onconfirm={() => void handleResetExam()}
	/>
{/if}
