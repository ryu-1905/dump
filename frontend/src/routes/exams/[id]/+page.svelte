<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { getExamOverview, resetExamProgress } from '#lib/api/exams';
	import { headerState } from '#lib/state/header.svelte';
	import type {
		ExamCaseStudySummary,
		ExamDetail,
		ExamMockExamSummary,
		ExamQuestionTypeSummary,
		ExamTopic,
		QuestionType
	} from '#lib/types/exam';

	let examId = $derived(page.params.id ?? '');

	let exam = $state<ExamDetail | null>(null);
	let loading = $state(true);
	let resetting = $state(false);
	let error = $state<string | null>(null);
	let activeTab = $state<'topics' | 'types' | 'case_studies' | 'mock_exams'>('topics');
	let jumpInput = $state('');
	let jumpError = $state<string | null>(null);

	let resumeIndex = $derived(
		exam?.lastQuestionIndex && exam.lastQuestionIndex <= exam.totalQuestions
			? exam.lastQuestionIndex
			: 1
	);

	let questionTypes = $derived(exam?.questionTypes ?? []);
	let caseStudies = $derived(exam?.caseStudies ?? []);
	let mockExams = $derived(exam?.mockExams ?? []);
	let totalCaseStudyQuestions = $derived(
		caseStudies.reduce((acc, cs) => acc + cs.questionCount, 0)
	);
	let totalCaseStudyAnswered = $derived(
		caseStudies.reduce((acc, cs) => acc + (cs.answeredCount ?? 0), 0)
	);
	let firstCaseStudyStart = $derived(caseStudies[0]?.startQuestionIndex ?? 1);
	let continueCaseStudyQ = $derived(
		caseStudies.find((cs) => cs.continueQuestionIndex)?.continueQuestionIndex ?? null
	);

	function getPracticeQuery(
		options: {
			topicId?: string;
			caseStudyId?: string;
			questionType?: QuestionType;
			mockExamId?: string;
			q?: number;
		} = {}
	): string {
		const parts: string[] = [];
		if (options.topicId) parts.push(`topic=${encodeURIComponent(options.topicId)}`);
		if (options.caseStudyId) parts.push(`case_study=${encodeURIComponent(options.caseStudyId)}`);
		if (options.questionType) parts.push(`question_type=${encodeURIComponent(options.questionType)}`);
		if (options.mockExamId) parts.push(`mock_exam=${encodeURIComponent(options.mockExamId)}`);
		if (options.q !== undefined) parts.push(`q=${encodeURIComponent(String(options.q))}`);
		return parts.length > 0 ? `?${parts.join('&')}` : '';
	}

	function getTopicPracticeQuery(topic: ExamTopic): string {
		const targetQ = topic.continueQuestionIndex ?? topic.startQuestionIndex ?? 1;
		return getPracticeQuery({ topicId: topic.id, q: targetQ });
	}

	function getQuestionTypePracticeQuery(item: ExamQuestionTypeSummary): string {
		const targetQ = item.continueQuestionIndex ?? item.startQuestionIndex ?? 1;
		return getPracticeQuery({ questionType: item.questionType, q: targetQ });
	}

	function getCaseStudyPracticeQuery(cs: ExamCaseStudySummary): string {
		const targetQ = cs.continueQuestionIndex ?? cs.startQuestionIndex ?? 1;
		return getPracticeQuery({ caseStudyId: cs.id, q: targetQ });
	}

	function getMockExamPracticeQuery(me: ExamMockExamSummary): string {
		const targetQ = me.continueQuestionIndex ?? me.startQuestionIndex ?? 1;
		return getPracticeQuery({ mockExamId: me.id, q: targetQ });
	}

	function questionTypeDisplayName(type: QuestionType): { en: string; vi: string } {
		switch (type) {
			case 'single_choice':
				return { en: 'Single Choice', vi: 'Trắc nghiệm 1 đáp án' };
			case 'multiple_choice':
				return { en: 'Multiple Choice', vi: 'Trắc nghiệm nhiều đáp án' };
			case 'hotspot':
				return { en: 'Hotspot (Dropdown / Yes-No)', vi: 'Hotspot (Dropdown / Đúng-Sai)' };
			case 'drag_drop':
				return { en: 'Drag & Drop (Match / Order)', vi: 'Kéo & Thả (Ghép / Sắp xếp)' };
			case 'simulation':
				return { en: 'Simulation / Lab', vi: 'Mô phỏng / Thực hành' };
		}
	}

	async function handleJumpSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (!exam) return;
		const raw = String(jumpInput ?? '').trim();
		const parsed = raw ? Number(raw) : NaN;
		if (!Number.isInteger(parsed) || parsed < 1 || parsed > exam.totalQuestions) {
			jumpError = `Enter a question number from 1 to ${exam.totalQuestions}.`;
			return;
		}
		jumpError = null;
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(`${resolve('/exams/[id]/practice', { id: examId })}${getPracticeQuery({ q: parsed })}`);
	}

	async function loadOverview(id: string) {
		loading = true;
		error = null;
		try {
			const detail = await getExamOverview(id);
			exam = detail;
			headerState.examCode = detail.code;
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to load exam';
		} finally {
			loading = false;
		}
	}

	async function handleResetExam() {
		if (!examId || resetting) return;
		resetting = true;
		error = null;
		try {
			await resetExamProgress(examId);
			await loadOverview(examId);
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to reset exam progress';
		} finally {
			resetting = false;
		}
	}

	onMount(() => {
		if (examId) {
			void loadOverview(examId);
		}
		return () => {
			headerState.examCode = null;
		};
	});
</script>

<section class="space-y-6">
	<!-- Top Navigation -->
	<div class="flex flex-wrap items-center justify-between gap-3">
		<a
			href={resolve('/')}
			class="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text"
		>
			← Back to exams
		</a>

		{#if exam}
			<div class="flex items-center gap-3 text-xs text-text-muted">
				<span>
					Answered: <strong class="font-medium text-text">{exam.answeredCount}</strong> / {exam.totalQuestions}
				</span>
			</div>
		{/if}
	</div>

	{#if loading}
		<div class="h-72 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
	{:else if error && !exam}
		<div class="rounded-xl border border-red-500/30 bg-red-500/10 p-6 text-sm text-red-300">
			<p class="font-medium">Unable to load exam</p>
			<p class="mt-1 text-xs text-red-300/80">{error}</p>
			<a
				href={resolve('/')}
				class="mt-4 inline-block rounded-lg border border-border bg-bg px-3 py-1.5 text-xs font-medium text-text hover:bg-surface"
			>
				Return Home
			</a>
		</div>
	{:else if exam}
		<div class="space-y-6">
			<!-- Basic Info & Intro -->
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

				<h1 class="mt-3 text-xl font-bold tracking-tight text-text sm:text-2xl">
					{exam.title}
				</h1>
				<p class="mt-2 text-sm leading-relaxed text-text-muted">
					{exam.description}
				</p>
				{#if headerState.showVi && exam.descriptionVi}
					<p class="mt-1.5 text-sm leading-relaxed text-accent/90">
						{exam.descriptionVi}
					</p>
				{/if}

				<!-- Summary Stats -->
				<div class="mt-5 grid grid-cols-2 gap-3">
					<div class="rounded-lg border border-border bg-bg p-3.5">
						<p class="text-xs text-text-muted">Total Questions</p>
						<p class="mt-1 text-lg font-semibold text-text">{exam.totalQuestions}</p>
					</div>
					<div class="rounded-lg border border-border bg-bg p-3.5">
						<p class="text-xs text-text-muted">Completed</p>
						<p class="mt-1 text-lg font-semibold text-text">
							{exam.answeredCount} / {exam.totalQuestions}
						</p>
					</div>
				</div>

				<!-- Action Buttons + Quick Question Jump -->
				<!-- eslint-disable svelte/no-navigation-without-resolve -->
				<div class="mt-6 flex flex-wrap items-center justify-between gap-3">
					<div class="flex flex-wrap items-center gap-3">
						{#if resumeIndex > 1}
							<a
								href={`${resolve('/exams/[id]/practice', { id: examId })}${getPracticeQuery({ q: resumeIndex })}`}
								class="rounded-lg bg-accent px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-accent-hover"
							>
								Continue from #{resumeIndex}
							</a>
							<a
								href={`${resolve('/exams/[id]/practice', { id: examId })}${getPracticeQuery({ q: 1 })}`}
								class="rounded-lg border border-border bg-bg px-4 py-2.5 text-sm font-medium text-text transition-colors hover:bg-surface-hover"
							>
								Start from #1
							</a>
						{:else}
							<a
								href={`${resolve('/exams/[id]/practice', { id: examId })}${getPracticeQuery({ q: 1 })}`}
								class="rounded-lg bg-accent px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-accent-hover"
							>
								Start Practice
							</a>
						{/if}

						{#if exam.answeredCount > 0 || exam.lastQuestionIndex !== null}
							<button
								type="button"
								disabled={resetting}
								onclick={() => void handleResetExam()}
								class="rounded-lg border border-border bg-bg px-4 py-2.5 text-sm font-medium text-text-muted transition-colors hover:border-red-500/40 hover:text-red-300 disabled:opacity-50"
							>
								{resetting ? 'Resetting...' : 'Reset progress'}
							</button>
						{/if}
					</div>

					<form onsubmit={handleJumpSubmit} class="flex items-center gap-1.5">
						<input
							type="text"
							inputmode="numeric"
							bind:value={jumpInput}
							oninput={() => (jumpError = null)}
							placeholder={`Jump to # (1-${exam.totalQuestions})`}
							aria-label="Jump to question number"
							class="w-44 rounded-lg border border-border bg-bg px-3 py-2 text-xs text-text placeholder:text-text-muted focus:border-accent focus:outline-none"
						/>
						<button
							type="submit"
							aria-label="Jump to question"
							class="rounded-lg border border-border bg-bg px-3 py-2 text-xs font-semibold text-text transition-colors hover:bg-surface-hover"
						>
							→
						</button>
					</form>
				</div>
				{#if jumpError}
					<p class="mt-2 text-xs text-red-400">{jumpError}</p>
				{/if}
				<!-- eslint-enable svelte/no-navigation-without-resolve -->
			</div>

			<!-- Breakdown Tabs: Topics / Question Types / Case Studies -->
			<div class="rounded-xl border border-border bg-surface p-6">
				<div class="flex flex-wrap items-center justify-between gap-3">
					<div
						role="tablist"
						aria-label="Exam question breakdown"
						class="inline-flex flex-wrap gap-1 rounded-lg border border-border bg-bg p-1 text-xs"
					>
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === 'topics'}
							onclick={() => (activeTab = 'topics')}
							class={[
								'rounded-md px-3 py-1.5 font-medium transition-colors',
								activeTab === 'topics'
									? 'bg-accent text-white'
									: 'text-text-muted hover:text-text'
							]}
						>
							Topics ({exam.topics.length})
						</button>
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === 'types'}
							onclick={() => (activeTab = 'types')}
							class={[
								'rounded-md px-3 py-1.5 font-medium transition-colors',
								activeTab === 'types'
									? 'bg-accent text-white'
									: 'text-text-muted hover:text-text'
							]}
						>
							Question Types ({questionTypes.length})
						</button>
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === 'case_studies'}
							onclick={() => (activeTab = 'case_studies')}
							class={[
								'rounded-md px-3 py-1.5 font-medium transition-colors',
								activeTab === 'case_studies'
									? 'bg-accent text-white'
									: 'text-text-muted hover:text-text'
							]}
						>
							Case Studies ({caseStudies.length})
						</button>
						<button
							type="button"
							role="tab"
							aria-selected={activeTab === 'mock_exams'}
							onclick={() => (activeTab = 'mock_exams')}
							class={[
								'rounded-md px-3 py-1.5 font-medium transition-colors',
								activeTab === 'mock_exams'
									? 'bg-accent text-white'
									: 'text-text-muted hover:text-text'
							]}
						>
							Mock Exams ({mockExams.length})
						</button>
					</div>
				</div>

				{#if activeTab === 'topics'}
					<div class="mt-4 divide-y divide-border rounded-lg border border-border bg-bg">
						{#each exam.topics as topic, i (topic.id)}
							{@const share =
								exam.totalQuestions > 0
									? Math.round((topic.questionCount / exam.totalQuestions) * 100)
									: 0}
							{@const topicAnswered = topic.answeredCount ?? 0}
							{@const isContinueTopic = Boolean(topic.continueQuestionIndex)}
							<div
								class="flex flex-col justify-between gap-3 px-4 py-3.5 sm:flex-row sm:items-center"
							>
								<div class="min-w-0">
									<p class="truncate text-sm font-medium text-text">
										{i + 1}. {topic.name}
									</p>
									{#if headerState.showVi && topic.nameVi}
										<p class="mt-0.5 truncate text-xs text-accent/90">{topic.nameVi}</p>
									{/if}
									<p class="mt-0.5 text-xs text-text-muted">
										{topicAnswered}/{topic.questionCount} answered · {share}% of exam
									</p>
								</div>

								<div class="flex shrink-0 items-center gap-2.5">
									<span
										class="rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-text-muted"
									>
										{topic.questionCount} questions
									</span>
									<!-- eslint-disable svelte/no-navigation-without-resolve -->
									<a
										href={`${resolve('/exams/[id]/practice', { id: examId })}${getTopicPracticeQuery(topic)}`}
										class={[
											'rounded-lg px-3.5 py-1.5 text-xs font-semibold transition-colors',
											isContinueTopic
												? 'bg-accent text-white hover:bg-accent-hover'
												: 'border border-border bg-surface text-text hover:bg-surface-hover'
										]}
									>
										{isContinueTopic ? 'Continue' : 'Start'}
									</a>
									<!-- eslint-enable svelte/no-navigation-without-resolve -->
								</div>
							</div>
						{/each}
					</div>
				{:else if activeTab === 'types'}
					<div class="mt-4 divide-y divide-border rounded-lg border border-border bg-bg">
						{#each questionTypes as item (item.questionType)}
							{@const labels = questionTypeDisplayName(item.questionType)}
							{@const share =
								exam.totalQuestions > 0
									? Math.round((item.questionCount / exam.totalQuestions) * 100)
									: 0}
							{@const typeAnswered = item.answeredCount ?? 0}
							{@const isContinueType = Boolean(item.continueQuestionIndex)}
							<div
								class="flex flex-col justify-between gap-3 px-4 py-3.5 sm:flex-row sm:items-center"
							>
								<div class="min-w-0">
									<p class="truncate text-sm font-medium text-text">{labels.en}</p>
									{#if headerState.showVi}
										<p class="mt-0.5 truncate text-xs text-accent/90">{labels.vi}</p>
									{/if}
									<p class="mt-0.5 text-xs text-text-muted">
										{typeAnswered}/{item.questionCount} answered · {share}% of exam
									</p>
								</div>

								<div class="flex shrink-0 items-center gap-2.5">
									<span
										class="rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-text-muted"
									>
										{item.questionCount} questions
									</span>
									<!-- eslint-disable svelte/no-navigation-without-resolve -->
									<a
										href={`${resolve('/exams/[id]/practice', { id: examId })}${getQuestionTypePracticeQuery(item)}`}
										class={[
											'rounded-lg px-3.5 py-1.5 text-xs font-semibold transition-colors',
											isContinueType
												? 'bg-accent text-white hover:bg-accent-hover'
												: 'border border-border bg-surface text-text hover:bg-surface-hover'
										]}
									>
										{isContinueType ? 'Continue' : 'Start'}
									</a>
									<!-- eslint-enable svelte/no-navigation-without-resolve -->
								</div>
							</div>
						{/each}
					</div>
				{:else if activeTab === 'case_studies'}
					{#if totalCaseStudyQuestions > 0}
						{@const isContinueAnyCs = Boolean(continueCaseStudyQ)}
						<div class="mt-4 flex flex-wrap items-center justify-between gap-2 text-xs">
							<span class="text-text-muted">
								{totalCaseStudyAnswered}/{totalCaseStudyQuestions} answered across {caseStudies.length}
								case studies
							</span>
							<!-- eslint-disable svelte/no-navigation-without-resolve -->
							<a
								href={`${resolve('/exams/[id]/practice', { id: examId })}${getPracticeQuery({
									caseStudyId: '__any__',
									q: continueCaseStudyQ ?? firstCaseStudyStart
								})}`}
								class={[
									'rounded-lg px-3 py-1.5 text-xs font-semibold transition-colors',
									isContinueAnyCs
										? 'bg-accent text-white hover:bg-accent-hover'
										: 'border border-border bg-bg text-text hover:bg-surface-hover'
								]}
							>
								{isContinueAnyCs
									? `Continue All Case Studies (#${continueCaseStudyQ})`
									: `Practice All (${totalCaseStudyQuestions})`}
							</a>
							<!-- eslint-enable svelte/no-navigation-without-resolve -->
						</div>
					{/if}
					<div class="mt-3 divide-y divide-border rounded-lg border border-border bg-bg">
						{#if caseStudies.length === 0}
							<p class="px-4 py-6 text-center text-xs text-text-muted">
								No case studies found in this exam.
							</p>
						{:else}
							{#each caseStudies as cs, i (cs.id)}
								{@const share =
									exam.totalQuestions > 0
										? Math.round((cs.questionCount / exam.totalQuestions) * 100)
										: 0}
								{@const csAnswered = cs.answeredCount ?? 0}
								{@const isContinueCs = Boolean(cs.continueQuestionIndex)}
								<div
									class="flex flex-col justify-between gap-3 px-4 py-3.5 sm:flex-row sm:items-center"
								>
									<div class="min-w-0">
										<p class="truncate text-sm font-medium text-text">
											{i + 1}. {cs.title}
										</p>
										{#if headerState.showVi && cs.titleVi}
											<p class="mt-0.5 truncate text-xs text-accent/90">{cs.titleVi}</p>
										{/if}
										<p class="mt-0.5 text-xs text-text-muted">
											{csAnswered}/{cs.questionCount} answered · {share}% of exam
										</p>
									</div>

									<div class="flex shrink-0 items-center gap-2.5">
										<span
											class="rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-text-muted"
										>
											{cs.questionCount} questions
										</span>
										<!-- eslint-disable svelte/no-navigation-without-resolve -->
										<a
											href={`${resolve('/exams/[id]/practice', { id: examId })}${getCaseStudyPracticeQuery(cs)}`}
											class={[
												'rounded-lg px-3.5 py-1.5 text-xs font-semibold transition-colors',
												isContinueCs
													? 'bg-accent text-white hover:bg-accent-hover'
													: 'border border-border bg-surface text-text hover:bg-surface-hover'
											]}
										>
											{isContinueCs ? 'Continue' : 'Start'}
										</a>
										<!-- eslint-enable svelte/no-navigation-without-resolve -->
									</div>
								</div>
							{/each}
						{/if}
					</div>
				{:else}
					<div class="mt-4 divide-y divide-border rounded-lg border border-border bg-bg">
						{#if mockExams.length === 0}
							<p class="px-4 py-6 text-center text-xs text-text-muted">
								No mock exams configured for this exam yet.
							</p>
						{:else}
							{#each mockExams as me, i (me.id)}
								{@const meAnswered = me.answeredCount ?? 0}
								{@const isContinueMock = Boolean(me.continueQuestionIndex)}
								<div
									class="flex flex-col justify-between gap-3 px-4 py-3.5 sm:flex-row sm:items-center"
								>
									<div class="min-w-0">
										<p class="truncate text-sm font-medium text-text">
											{i + 1}. {me.title}
										</p>
										{#if headerState.showVi && me.titleVi}
											<p class="mt-0.5 truncate text-xs text-accent/90">{me.titleVi}</p>
										{/if}
										<p class="mt-0.5 text-xs text-text-muted">
											{meAnswered}/{me.questionCount} answered · {me.durationMinutes} min · Pass {me.passingScore}/1000
										</p>
									</div>

									<div class="flex shrink-0 items-center gap-2.5">
										<span
											class="rounded-md border border-border bg-surface px-2.5 py-1 text-xs font-medium text-text-muted"
										>
											{me.questionCount} questions
										</span>
										<!-- eslint-disable svelte/no-navigation-without-resolve -->
										<a
											href={`${resolve('/exams/[id]/practice', { id: examId })}${getMockExamPracticeQuery(me)}`}
											class={[
												'rounded-lg px-3.5 py-1.5 text-xs font-semibold transition-colors',
												isContinueMock
													? 'bg-accent text-white hover:bg-accent-hover'
													: 'border border-border bg-surface text-text hover:bg-surface-hover'
											]}
										>
											{isContinueMock ? 'Continue' : 'Start'}
										</a>
										<!-- eslint-enable svelte/no-navigation-without-resolve -->
									</div>
								</div>
							{/each}
						{/if}
					</div>
				{/if}
			</div>
		</div>
	{/if}
</section>
