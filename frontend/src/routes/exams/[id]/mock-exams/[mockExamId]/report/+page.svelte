<script lang="ts">
	import { onDestroy } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getMockExamReport, resetExamProgress } from '#lib/api/exams';
	import { headerState } from '#lib/state/header.svelte';
	import type { MockExamQuestionReportItem, MockExamReport } from '#lib/types/exam';

	type ReportFilter = 'all' | 'incorrect' | 'flagged' | 'unanswered';

	let examId = $derived(page.params.id ?? '');
	let mockExamId = $derived(page.params.mockExamId ?? '');

	let elapsedSeconds = $derived.by<number | null>(() => {
		const raw = page.url.searchParams.get('elapsed');
		if (!raw) return null;
		const parsed = Number(raw);
		return Number.isInteger(parsed) && parsed >= 0 ? parsed : null;
	});

	let report = $state<MockExamReport | null>(null);
	let loading = $state(true);
	let resetting = $state(false);
	let error = $state<string | null>(null);
	let activeFilter = $state<ReportFilter>('all');

	let requestToken = 0;

	let filteredQuestions = $derived.by<MockExamQuestionReportItem[]>(() => {
		if (!report) return [];
		switch (activeFilter) {
			case 'incorrect':
				return report.questions.filter((q) => q.status === 'incorrect');
			case 'flagged':
				return report.questions.filter((q) => q.isFlagged);
			case 'unanswered':
				return report.questions.filter((q) => q.status === 'unanswered');
			case 'all':
			default:
				return report.questions;
		}
	});

	function formatDuration(seconds: number): string {
		const mins = Math.floor(seconds / 60);
		const secs = seconds % 60;
		return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
	}

	function getQuestionHref(questionIndex: number): string {
		const base = resolve('/exams/[id]/practice', { id: examId });
		return `${base}?mock_exam=${encodeURIComponent(mockExamId)}&q=${encodeURIComponent(String(questionIndex))}`;
	}

	async function loadReport(eId: string, mId: string) {
		const token = ++requestToken;
		loading = true;
		error = null;
		try {
			const data = await getMockExamReport(eId, mId);
			if (token !== requestToken) return;
			report = data;
			headerState.examCode = data.examCode;
		} catch (err) {
			if (token !== requestToken) return;
			error = err instanceof Error ? err.message : 'Failed to load mock exam report';
		} finally {
			if (token === requestToken) {
				loading = false;
			}
		}
	}

	async function handleResetMockExam() {
		if (!examId || !mockExamId || resetting) return;
		resetting = true;
		error = null;
		try {
			await resetExamProgress(examId, { mockExamId });
			const base = resolve('/exams/[id]/practice', { id: examId });
			await goto(`${base}?mock_exam=${encodeURIComponent(mockExamId)}`);
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to reset mock exam';
			resetting = false;
		}
	}

	$effect(() => {
		if (examId && mockExamId) {
			void loadReport(examId, mockExamId);
		}
	});

	onDestroy(() => {
		headerState.examCode = null;
	});
</script>

<section class="space-y-6">
	<!-- Top Navigation -->
	<div class="flex flex-wrap items-center justify-between gap-3">
		<a
			href={resolve('/exams/[id]', { id: examId })}
			class="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text"
		>
			← Exam overview
		</a>

		{#if report}
			<button
				type="button"
				disabled={resetting}
				onclick={() => void handleResetMockExam()}
				class="rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-text-muted transition-colors hover:border-red-500/40 hover:text-red-300 disabled:opacity-50"
			>
				{resetting
					? headerState.showVi
						? 'Đang đặt lại...'
						: 'Resetting...'
					: headerState.showVi
						? 'Làm lại đề mock'
						: 'Reset mock exam'}
			</button>
		{/if}
	</div>

	{#if loading}
		<div class="h-72 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
	{:else if error}
		<div class="rounded-xl border border-red-500/30 bg-red-500/10 p-6 text-sm text-red-300">
			<p class="font-medium">
				{headerState.showVi ? 'Không thể tải báo cáo kết quả' : 'Unable to load mock exam report'}
			</p>
			<p class="mt-1 text-xs text-red-300/80">{error}</p>
			<a
				href={resolve('/exams/[id]', { id: examId })}
				class="mt-4 inline-block rounded-lg border border-border bg-bg px-3 py-1.5 text-xs font-medium text-text hover:bg-surface"
			>
				{headerState.showVi ? 'Quay lại tổng quan' : 'Back to overview'}
			</a>
		</div>
	{:else if report}
		{@const displayTitle = headerState.showVi && report.titleVi ? report.titleVi : report.title}
		<!-- Summary Card -->
		<div class="space-y-5 rounded-xl border border-border bg-surface p-6">
			<div class="flex flex-wrap items-start justify-between gap-4 border-b border-border pb-4">
				<div class="space-y-1.5">
					<div class="flex flex-wrap items-center gap-2">
						<span
							class="rounded-md border border-border bg-bg px-2.5 py-0.5 font-mono text-xs font-semibold text-text"
						>
							{report.examCode}
						</span>
						<span class="text-xs text-text-muted">{report.examTitle}</span>
					</div>
					<h1 class="text-xl font-bold tracking-tight text-text sm:text-2xl">
						{displayTitle}
					</h1>
				</div>

				<span
					class={[
						'inline-flex items-center rounded-full border px-4 py-1.5 text-sm font-bold tracking-wide uppercase',
						report.passed
							? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
							: 'border-red-500/40 bg-red-500/15 text-red-300'
					]}
				>
					{report.passed
						? headerState.showVi
							? 'ĐẠT · PASS'
							: 'PASS'
						: headerState.showVi
							? 'CHƯA ĐẠT · FAIL'
							: 'FAIL'}
				</span>
			</div>

			<div class="grid gap-4 sm:grid-cols-2">
				<!-- Score & Percentage -->
				<div class="rounded-lg border border-border bg-bg p-4">
					<p class="text-xs font-medium tracking-wide text-text-muted uppercase">
						{headerState.showVi ? 'Điểm số & Tỷ lệ' : 'Score & Percentage'}
					</p>
					<div class="mt-2 flex items-baseline gap-3">
						<span
							class={[
								'text-3xl font-bold tabular-nums',
								report.passed ? 'text-emerald-300' : 'text-red-300'
							]}
						>
							{report.scaledScore}
						</span>
						<span class="text-sm text-text-muted">/ 1000</span>
						<span
							class="rounded-md border border-border bg-surface px-2 py-0.5 text-xs font-semibold text-text tabular-nums"
						>
							{report.percentage.toFixed(1)}%
						</span>
					</div>
					<p class="mt-2 text-xs text-text-muted">
						{headerState.showVi ? 'Điểm đạt tối thiểu:' : 'Passing score:'}
						<strong class="font-medium text-text">{report.passingScore}</strong>
						· {headerState.showVi ? 'Điểm thực tế:' : 'Raw points:'}
						<strong class="font-medium text-text"
							>{report.earnedPoints} / {report.totalMaxPoints}</strong
						>
					</p>
				</div>

				<!-- Time Taken -->
				<div class="rounded-lg border border-border bg-bg p-4">
					<p class="text-xs font-medium tracking-wide text-text-muted uppercase">
						{headerState.showVi ? 'Thời gian làm bài' : 'Time Taken'}
					</p>
					{#if elapsedSeconds !== null}
						{@const avgSeconds =
							report.totalQuestions > 0
								? Math.round(elapsedSeconds / report.totalQuestions)
								: 0}
						<div class="mt-2 flex items-baseline gap-2.5">
							<span class="font-mono text-3xl font-bold text-text tabular-nums">
								{formatDuration(elapsedSeconds)}
							</span>
							<span class="text-sm text-text-muted">
								/ {report.durationMinutes}:00
							</span>
						</div>
						<p class="mt-2 text-xs text-text-muted">
							{headerState.showVi ? 'Trung bình:' : 'Average:'}
							<strong class="font-medium text-text">{avgSeconds}s</strong>
							{headerState.showVi ? '/ câu' : '/ question'}
						</p>
					{:else}
						<div class="mt-2 flex items-baseline gap-2">
							<span class="text-2xl font-bold text-text tabular-nums">
								{report.durationMinutes} {headerState.showVi ? 'phút' : 'min'}
							</span>
						</div>
						<p class="mt-2 text-xs text-text-muted">
							{headerState.showVi
								? 'Chưa bật bộ đếm thời gian khi làm bài.'
								: 'Timer was not enabled during this attempt.'}
						</p>
					{/if}
				</div>
			</div>

			{#if !report.passed && report.questionsNeededToPass > 0}
				<div
					class="rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-3 text-xs leading-relaxed text-amber-200"
				>
					{#if headerState.showVi}
						Bạn cần làm đúng thêm khoảng
						<strong class="font-semibold text-amber-100"
							>{report.questionsNeededToPass} câu</strong
						>{#if report.pointsNeededToPass !== report.questionsNeededToPass}
							&nbsp;(tương đương <strong class="font-semibold text-amber-100"
								>{report.pointsNeededToPass} điểm</strong
							>){/if}
						nữa để đạt ngưỡng <strong class="font-semibold text-amber-100"
							>{report.passingScore}/1000</strong
						>.
					{:else}
						You need approximately
						<strong class="font-semibold text-amber-100"
							>{report.questionsNeededToPass} more correct question(s)</strong
						>{#if report.pointsNeededToPass !== report.questionsNeededToPass}
							&nbsp;(<strong class="font-semibold text-amber-100"
								>{report.pointsNeededToPass} points</strong
							>){/if}
						to reach the passing score of
						<strong class="font-semibold text-amber-100">{report.passingScore}/1000</strong>.
					{/if}
				</div>
			{/if}
		</div>

		<!-- Topic Breakdown -->
		<div class="space-y-4 rounded-xl border border-border bg-surface p-6">
			<h2 class="text-sm font-semibold tracking-wide text-text uppercase">
				{headerState.showVi ? 'Phân tích theo Topic' : 'Performance by Topic'}
			</h2>
			<div class="space-y-3.5">
				{#each report.topics as topic (topic.id)}
					{@const topicLabel = headerState.showVi && topic.nameVi ? topic.nameVi : topic.name}
					<div class="space-y-1.5">
						<div class="flex flex-wrap items-center justify-between gap-2 text-xs">
							<span class="font-medium text-text">{topicLabel}</span>
							<span class="text-text-muted tabular-nums">
								<strong class="font-semibold text-text">{topic.percentage.toFixed(1)}%</strong>
								({topic.correctCount}/{topic.questionCount}
								{headerState.showVi ? 'câu đúng' : 'correct'})
							</span>
						</div>
						<div class="h-2.5 w-full overflow-hidden rounded-full bg-bg">
							<div
								class={[
									'h-full rounded-full transition-all',
									topic.percentage >= 70
										? 'bg-emerald-500'
										: topic.percentage >= 50
											? 'bg-amber-500'
											: 'bg-red-500'
								]}
								style="width: {Math.min(100, Math.max(0, topic.percentage))}%"
							></div>
						</div>
					</div>
				{/each}
			</div>
		</div>

		<!-- Question-by-Question Review -->
		<div class="space-y-4 rounded-xl border border-border bg-surface p-6">
			<div class="flex flex-wrap items-center justify-between gap-3">
				<h2 class="text-sm font-semibold tracking-wide text-text uppercase">
					{headerState.showVi ? 'Rà soát từng câu hỏi' : 'Question-by-Question Review'}
					<span class="ml-1.5 text-xs font-normal text-text-muted">
						({filteredQuestions.length})
					</span>
				</h2>

				<div class="flex flex-wrap items-center gap-1 rounded-lg border border-border bg-bg p-1 text-xs">
					<button
						type="button"
						onclick={() => (activeFilter = 'all')}
						class={[
							'rounded px-2.5 py-1 font-medium transition-colors',
							activeFilter === 'all' ? 'bg-accent text-white' : 'text-text-muted hover:text-text'
						]}
					>
						{headerState.showVi ? 'Tất cả' : 'All'}
					</button>
					<button
						type="button"
						onclick={() => (activeFilter = 'incorrect')}
						class={[
							'rounded px-2.5 py-1 font-medium transition-colors',
							activeFilter === 'incorrect'
								? 'bg-red-500 text-white'
								: 'text-text-muted hover:text-text'
						]}
					>
						{headerState.showVi ? 'Câu sai' : 'Incorrect'}
					</button>
					<button
						type="button"
						onclick={() => (activeFilter = 'flagged')}
						class={[
							'rounded px-2.5 py-1 font-medium transition-colors',
							activeFilter === 'flagged'
								? 'bg-amber-500 text-slate-950'
								: 'text-text-muted hover:text-text'
						]}
					>
						{headerState.showVi ? 'Đã Flag' : 'Flagged'}
					</button>
					<button
						type="button"
						onclick={() => (activeFilter = 'unanswered')}
						class={[
							'rounded px-2.5 py-1 font-medium transition-colors',
							activeFilter === 'unanswered'
								? 'bg-surface-hover text-text'
								: 'text-text-muted hover:text-text'
						]}
					>
						{headerState.showVi ? 'Chưa làm' : 'Unanswered'}
					</button>
				</div>
			</div>

			{#if filteredQuestions.length === 0}
				<p class="py-6 text-center text-xs text-text-muted">
					{headerState.showVi
						? 'Không có câu hỏi nào khớp bộ lọc hiện tại.'
						: 'No questions match the selected filter.'}
				</p>
			{:else}
				<div class="divide-y divide-border overflow-hidden rounded-lg border border-border bg-bg">
					{#each filteredQuestions as item (item.questionId)}
						{@const topicLabel =
							headerState.showVi && item.topicNameVi ? item.topicNameVi : item.topicName}
						<!-- eslint-disable svelte/no-navigation-without-resolve -->
						<a
							href={getQuestionHref(item.questionIndex)}
							target="_blank"
							rel="noopener noreferrer"
							class="flex flex-wrap items-center justify-between gap-3 px-4 py-3 text-xs transition-colors hover:bg-surface-hover"
						>
							<div class="flex min-w-0 flex-wrap items-center gap-2.5">
								<span class="w-8 font-mono font-semibold text-text">#{item.order}</span>
								<span
									class="rounded border border-border bg-surface px-1.5 py-0.5 font-mono text-[11px] text-text-muted"
								>
									Q#{item.questionIndex}
								</span>
								<span class="truncate text-text-muted">{topicLabel}</span>
								{#if item.isFlagged}
									<span
										class="inline-flex items-center gap-1 rounded border border-amber-500/40 bg-amber-500/15 px-1.5 py-0.5 text-[11px] font-medium text-amber-300"
									>
										⚑ {headerState.showVi ? 'Đánh dấu' : 'Flagged'}
									</span>
								{/if}
							</div>

							<div class="flex items-center gap-3">
								<span class="font-mono text-text-muted tabular-nums">
									{item.earnedPoints}/{item.maxPoints}
								</span>
								<span
									class={[
										'rounded-md border px-2 py-0.5 text-[11px] font-semibold',
										item.status === 'correct'
											? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
											: item.status === 'incorrect'
												? 'border-red-500/40 bg-red-500/15 text-red-300'
												: 'border-border bg-surface text-text-muted'
									]}
								>
									{item.status === 'correct'
										? headerState.showVi
											? 'Đúng'
											: 'Correct'
										: item.status === 'incorrect'
											? headerState.showVi
												? 'Sai'
												: 'Incorrect'
											: headerState.showVi
												? 'Chưa làm'
												: 'Unanswered'}
								</span>
								<span class="text-text-muted" aria-hidden="true">↗</span>
							</div>
						</a>
					{/each}
				</div>
			{/if}
		</div>
	{/if}
</section>
