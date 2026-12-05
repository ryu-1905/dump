<script lang="ts">
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { getMockExamReport, resetExamProgress } from '#lib/api/exams';
	import MockReportQuestionList from '#lib/components/practice/MockReportQuestionList.svelte';
	import MockReportSummaryCard from '#lib/components/practice/MockReportSummaryCard.svelte';
	import BackLink from '#lib/components/ui/BackLink.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ConfirmModal from '#lib/components/ui/ConfirmModal.svelte';
	import ErrorCard from '#lib/components/ui/ErrorCard.svelte';
	import { headerState } from '#lib/state/header.svelte';
	import { buildPracticeHref } from '#lib/utils/practice-url';
	import type { MockExamReport } from '#lib/types/exam';

	interface Props {
		examId: string;
		mockExamId: string;
		elapsedSeconds: number | null;
		onreset?: () => void;
	}

	let { examId, mockExamId, elapsedSeconds, onreset }: Props = $props();

	let report = $state.raw<MockExamReport | null>(null);
	let loading = $state(true);
	let resetting = $state(false);
	let confirmResetOpen = $state(false);
	let error = $state<string | null>(null);
	let resetError = $state<string | null>(null);

	let activeController: AbortController | null = null;
	let requestToken = 0;

	const loadReport = async (eId: string, mId: string) => {
		activeController?.abort();
		const controller = new AbortController();
		activeController = controller;
		const token = ++requestToken;

		loading = true;
		error = null;
		try {
			const data = await getMockExamReport(eId, mId, controller.signal);
			if (token !== requestToken) return;
			report = data;
			headerState.examCode = data.examCode;
		} catch (err) {
			if (token !== requestToken || controller.signal.aborted) return;
			error = err instanceof Error ? err.message : 'Failed to load mock exam report';
		} finally {
			if (token === requestToken) loading = false;
		}
	};

	const handleResetMockExam = async () => {
		if (!examId || !mockExamId || resetting) return;
		resetting = true;
		resetError = null;
		try {
			await resetExamProgress(examId, { mode: 'mock', id: mockExamId });
			confirmResetOpen = false;
			onreset?.();
			// eslint-disable-next-line svelte/no-navigation-without-resolve
			await goto(buildPracticeHref(examId, { mode: 'mock', id: mockExamId }));
		} catch (err) {
			resetError = err instanceof Error ? err.message : 'Failed to reset mock exam';
		} finally {
			resetting = false;
		}
	};

	$effect(() => {
		if (!examId || !mockExamId) return;
		const eId = examId;
		const mId = mockExamId;
		untrack(() => {
			report = null;
			confirmResetOpen = false;
			resetError = null;
			void loadReport(eId, mId);
		});
		return () => {
			activeController?.abort();
		};
	});
</script>

<section class="space-y-6">
	<div class="flex flex-wrap items-center justify-between gap-3">
		<BackLink
			href={buildPracticeHref(examId, { mode: 'mock', id: mockExamId })}
			label="Back to mock exam"
		/>
		{#if report && !loading && !error}
			<Button
				variant="danger"
				size="sm"
				disabled={resetting}
				onclick={() => {
					resetError = null;
					confirmResetOpen = true;
				}}
			>
				{resetting ? 'Resetting...' : 'Reset mock exam'}
			</Button>
		{/if}
	</div>

	{#if loading}
		<div class="h-64 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
	{:else if error}
		<ErrorCard title="Unable to load report" message={error}>
			<Button variant="primary" size="sm" onclick={() => void loadReport(examId, mockExamId)}>
				Retry
			</Button>
		</ErrorCard>
	{:else if report}
		<MockReportSummaryCard {report} {elapsedSeconds} showVi={headerState.showVi} />
		<MockReportQuestionList
			{examId}
			{mockExamId}
			questions={report.questions}
			showVi={headerState.showVi}
		/>
	{/if}
</section>

{#if confirmResetOpen}
	<ConfirmModal
		title="Reset mock exam?"
		message="This clears all submitted answers in this mock exam. Your review flags will be preserved."
		confirmLabel="Reset mock exam"
		busy={resetting}
		error={resetError}
		oncancel={() => {
			resetError = null;
			confirmResetOpen = false;
		}}
		onconfirm={() => void handleResetMockExam()}
	/>
{/if}
