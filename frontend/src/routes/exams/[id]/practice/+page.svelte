<script lang="ts">
	import { untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import CaseStudyPanel from '#lib/components/practice/CaseStudyPanel.svelte';
	import MockExamReportView from '#lib/components/practice/MockExamReportView.svelte';
	import PracticeTopBar from '#lib/components/practice/PracticeTopBar.svelte';
	import QuestionCard from '#lib/components/practice/QuestionCard.svelte';
	import QuestionNavigatorDrawer from '#lib/components/practice/QuestionNavigatorDrawer.svelte';
	import QuestionNotesCard from '#lib/components/practice/QuestionNotesCard.svelte';
	import QuestionSeriesPanel from '#lib/components/practice/QuestionSeriesPanel.svelte';
	import ScopeBadges from '#lib/components/practice/ScopeBadges.svelte';
	import SubmitMockConfirmModal from '#lib/components/practice/SubmitMockConfirmModal.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ConfirmModal from '#lib/components/ui/ConfirmModal.svelte';
	import ErrorCard from '#lib/components/ui/ErrorCard.svelte';
	import { headerState } from '#lib/state/header.svelte';
	import {
		AUTO_SUBMIT_STORAGE_KEY,
		createPracticeSession
	} from '#lib/state/practice-session.svelte';
	import { QUESTION_TYPES, questionTypeLabel } from '#lib/utils/practice-answers';
	import { buildPracticeHref, parsePracticeUrl } from '#lib/utils/practice-url';
	import type { QuestionFilter, ScopeBadgeItem } from '#lib/types/exam';

	const session = createPracticeSession();

	let examId = $derived(page.params.id ?? '');
	let parsedUrl = $derived(parsePracticeUrl(page.url));
	let modeParam = $derived(parsedUrl.mode);
	let scopeIdParam = $derived(parsedUrl.id);
	let filterParam = $derived(parsedUrl.filter);
	let questionParam = $derived(parsedUrl.q);
	let isMockReportView = $derived(
		modeParam === 'mock' && Boolean(scopeIdParam) && parsedUrl.view === 'report'
	);
	let elapsedParam = $derived.by(() => {
		const raw = page.url.searchParams.get('elapsed');
		if (!raw) return null;
		const parsed = Number(raw);
		return Number.isInteger(parsed) && parsed >= 0 ? parsed : null;
	});

	let showNavigator = $state(false);
	let showSubmitConfirm = $state(false);
	let showResetConfirm = $state(false);
	let resetConfirmError = $state<string | null>(null);

	let activeMockExam = $derived(
		modeParam === 'mock' && scopeIdParam
			? (session.exam?.mockExams.find((m) => m.id === scopeIdParam) ?? null)
			: null
	);
	let activeTopic = $derived(
		modeParam === 'topic' && scopeIdParam
			? (session.exam?.topics.find((t) => t.id === scopeIdParam) ?? null)
			: null
	);
	let activeQuestionType = $derived(
		modeParam === 'question_type'
			? (QUESTION_TYPES.find((qt) => qt === scopeIdParam) ?? null)
			: null
	);
	let activeCaseStudy = $derived(
		modeParam === 'case_study' && scopeIdParam
			? (session.exam?.caseStudies.find((cs) => cs.id === scopeIdParam) ?? null)
			: null
	);
	let activeSeries = $derived(
		modeParam === 'series' && scopeIdParam
			? (session.exam?.questionSeries.find((s) => s.id === scopeIdParam) ?? null)
			: null
	);
	let currentSeries = $derived(
		session.currentSeries ??
			(session.currentQuestion?.seriesId
				? (session.exam?.questionSeries.find((s) => s.id === session.currentQuestion?.seriesId) ??
					null)
				: null)
	);
	let maxExamQuestionIndex = $derived(
		session.exam
			? Math.max(
					session.exam.totalQuestions,
					session.exam.questionTypes.reduce((sum, qt) => sum + qt.questionCount, 0)
				)
			: 0
	);
	let mockUnansweredCount = $derived(
		activeMockExam
			? Math.max(0, activeMockExam.questionCount - (activeMockExam.answeredCount ?? 0))
			: 0
	);
	let scopeTotals = $derived.by(() => {
		if (!session.exam) return { total: null as number | null, answered: session.answeredCount };
		if (activeMockExam) {
			return {
				total: activeMockExam.questionCount,
				answered: activeMockExam.answeredCount ?? 0
			};
		}
		if (activeTopic) {
			return {
				total: activeTopic.questionCount,
				answered: activeTopic.answeredCount ?? 0
			};
		}
		if (activeQuestionType) {
			const matched = session.exam.questionTypes.find(
				(qt) => qt.questionType === activeQuestionType
			);
			return {
				total: matched?.questionCount ?? session.totalInScope,
				answered: matched?.answeredCount ?? 0
			};
		}
		if (activeCaseStudy) {
			return {
				total: activeCaseStudy.questionCount,
				answered: activeCaseStudy.answeredCount ?? 0
			};
		}
		if (modeParam === 'case_study') {
			return {
				total: session.exam.caseStudies.reduce((sum, cs) => sum + cs.questionCount, 0),
				answered: session.exam.caseStudies.reduce((sum, cs) => sum + (cs.answeredCount ?? 0), 0)
			};
		}
		if (activeSeries) {
			return {
				total: activeSeries.questionCount,
				answered: activeSeries.answeredCount ?? 0
			};
		}
		if (modeParam === 'series') {
			return {
				total: session.exam.questionSeries.reduce((sum, s) => sum + s.questionCount, 0),
				answered: session.exam.questionSeries.reduce((sum, s) => sum + (s.answeredCount ?? 0), 0)
			};
		}
		return { total: session.exam.totalQuestions, answered: session.answeredCount };
	});
	let shouldAutoSubmitOnNav = $derived(Boolean(activeMockExam) || session.autoSubmitSetting);

	let prevQuestionIndex = $derived(
		session.navMetrics.pos > 0 ? session.navItems[session.navMetrics.pos - 1].index : null
	);
	let nextQuestionIndex = $derived(
		session.navMetrics.pos >= 0 && session.navMetrics.pos < session.navItems.length - 1
			? session.navItems[session.navMetrics.pos + 1].index
			: null
	);
	let isMockExamLastQuestion = $derived(
		Boolean(activeMockExam) && filterParam === 'all' && nextQuestionIndex === null
	);

	let requiredChoiceCount = $derived.by(() => {
		const q = session.currentQuestion;
		if (!q) return 0;
		if (q.questionType === 'single_choice') return 1;
		if (q.questionType !== 'multiple_choice') return 0;
		const specCount = q.spec.requiredCount;
		if (typeof specCount === 'number' && Number.isInteger(specCount) && specCount > 0) {
			return specCount;
		}
		return Array.isArray(q.answerKey) && q.answerKey.length > 0 ? q.answerKey.length : 2;
	});

	let canSubmitInteractive = $derived.by(() => {
		const q = session.currentQuestion;
		if (!q || session.submitting) return false;
		switch (q.questionType) {
			case 'single_choice':
				return session.selectedOptionIds.length === 1;
			case 'multiple_choice':
				return requiredChoiceCount > 0 && session.selectedOptionIds.length === requiredChoiceCount;
			case 'hotspot':
				return q.spec.slots.every((s) => Boolean(session.mappingAnswer[s.id]));
			case 'drag_drop':
				return q.spec.targets.every((t) => Boolean(session.mappingAnswer[t.id]));
			case 'simulation':
				return false;
		}
	});

	let canResetQuestion = $derived(
		Boolean(session.currentQuestion && session.currentQuestion.questionType !== 'simulation') &&
			(session.currentAnswer !== null ||
				session.selectedOptionIds.length > 0 ||
				Object.keys(session.mappingAnswer).length > 0)
	);

	let scopeBadges = $derived.by((): readonly ScopeBadgeItem[] => {
		const badges: ScopeBadgeItem[] = [];
		if (activeMockExam) {
			badges.push({
				label:
					headerState.showVi && activeMockExam.title.vi
						? activeMockExam.title.vi
						: activeMockExam.title.en
			});
		}
		if (activeTopic) {
			badges.push({
				label: headerState.showVi && activeTopic.name.vi ? activeTopic.name.vi : activeTopic.name.en
			});
		}
		if (activeQuestionType) {
			badges.push({ label: `Type: ${questionTypeLabel(activeQuestionType, 0)}` });
		}
		if (modeParam === 'case_study' && !scopeIdParam) {
			badges.push({ label: 'All Case Studies' });
		}
		if (modeParam === 'series' && !scopeIdParam) {
			badges.push({ label: 'All Yes/No Series' });
		}
		if (session.currentCaseStudy) {
			const title =
				headerState.showVi && session.currentCaseStudy.title.vi
					? session.currentCaseStudy.title.vi
					: session.currentCaseStudy.title.en;
			badges.push({ label: `Case Study: ${title}`, muted: true });
		}
		if (currentSeries) {
			const title =
				headerState.showVi && currentSeries.title.vi
					? currentSeries.title.vi
					: currentSeries.title.en;
			badges.push({ label: title, muted: true });
		}
		return badges;
	});

	const navigatePractice = async (url: string, autoSubmit = false) => {
		if (
			autoSubmit &&
			shouldAutoSubmitOnNav &&
			!(await session.submitCurrentAnswer(
				examId,
				canSubmitInteractive,
				false,
				activeMockExam?.id ?? null
			))
		) {
			return;
		}
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(url);
	};

	const goToQuestion = (nextIndex: number | null, autoSubmit = false) =>
		nextIndex && nextIndex !== session.currentIndex
			? navigatePractice(
					buildPracticeHref(examId, {
						mode: modeParam,
						id: scopeIdParam,
						filter: filterParam,
						q: nextIndex
					}),
					autoSubmit
				)
			: Promise.resolve();

	const handleChoiceClick = (optionId: string) => {
		const q = session.currentQuestion;
		if (!q || session.submitting) return;
		if (q.questionType === 'single_choice') {
			session.selectedOptionIds = [optionId];
		} else if (q.questionType === 'multiple_choice') {
			if (session.selectedOptionIds.includes(optionId)) {
				session.selectedOptionIds = session.selectedOptionIds.filter((id) => id !== optionId);
			} else if (
				requiredChoiceCount === 0 ||
				session.selectedOptionIds.length < requiredChoiceCount
			) {
				session.selectedOptionIds = [...session.selectedOptionIds, optionId];
			}
		}
	};

	const navigateToMockReport = async () => {
		if (!activeMockExam) return;
		showSubmitConfirm = false;
		const base = buildPracticeHref(examId, {
			mode: 'mock',
			id: activeMockExam.id,
			view: 'report'
		});
		const elapsed = session.timer.getElapsedSeconds();
		const target = elapsed !== null ? `${base}&elapsed=${elapsed}` : base;
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(target);
	};

	const handleSubmitMockExamClick = async () => {
		if (
			!activeMockExam ||
			!(await session.submitCurrentAnswer(examId, canSubmitInteractive, false, activeMockExam.id))
		) {
			return;
		}
		if (mockUnansweredCount > 0) {
			showSubmitConfirm = true;
			return;
		}
		await navigateToMockReport();
	};

	$effect(() => {
		untrack(() => session.hydrateAutoSubmit());
	});

	$effect(() => {
		if (session.exam) {
			headerState.examCode = session.exam.code;
		}
	});

	$effect(() => {
		if (!examId) return;
		if (isMockReportView) {
			untrack(() => session.abort());
			return;
		}
		void session.loadQuestion(examId, modeParam, scopeIdParam, filterParam, questionParam);
	});

	$effect(() => {
		if (isMockReportView) {
			untrack(() => session.timer.pause());
			return;
		}
		if (!activeMockExam || !session.timer.enabled || !session.timer.running) return;
		const intervalId = setInterval(() => session.timer.tick(), 1000);
		return () => clearInterval(intervalId);
	});

	$effect(() => () => {
		session.abort();
		headerState.examCode = null;
	});

	let isScoped = $derived(modeParam !== 'all');
	let resetScopeLabel = $derived(
		activeMockExam || modeParam === 'all' ? 'Reset exam' : 'Reset section'
	);
	let resetQuestionLabel = $derived(activeMockExam ? 'Reset answer' : 'Reset question');
</script>

<svelte:window
	onstorage={(e: StorageEvent) => {
		if (e.key === AUTO_SUBMIT_STORAGE_KEY) {
			session.autoSubmitSetting = e.newValue !== 'false';
		}
	}}
/>

{#if isMockReportView && scopeIdParam}
	<MockExamReportView
		{examId}
		mockExamId={scopeIdParam}
		elapsedSeconds={elapsedParam}
		onreset={() => {
			if (session.timer.enabled) session.timer.reset();
		}}
	/>
{:else}
	<section class="space-y-6">
		<PracticeTopBar
			{examId}
			totalQuestions={scopeTotals.total}
			totalInScope={session.totalInScope}
			answeredCount={scopeTotals.answered}
			flaggedCount={isScoped ? session.navMetrics.flagged : session.flaggedCount}
			isMockExam={Boolean(activeMockExam)}
			timerEnabled={session.timer.enabled}
			timerRunning={session.timer.running}
			remainingSeconds={session.timer.remainingSeconds}
			autoSubmitChecked={shouldAutoSubmitOnNav}
			{canResetQuestion}
			{resetQuestionLabel}
			resettingExam={session.resettingExam}
			{resetScopeLabel}
			{showNavigator}
			submitting={session.submitting}
			ontoggletimer={session.timer.toggleEnabled}
			ontogglestart={session.timer.toggleRunning}
			onresettimer={session.timer.reset}
			ontoggleautosubmit={() => session.toggleAutoSubmit(Boolean(activeMockExam))}
			onresetquestion={() =>
				void session.resetQuestion(examId, canResetQuestion, activeMockExam?.id ?? null)}
			onresetexam={() => {
				resetConfirmError = null;
				showResetConfirm = true;
			}}
			ontogglenav={() => (showNavigator = !showNavigator)}
			onsubmitmock={() => void handleSubmitMockExamClick()}
		/>

		{#if session.loading}
			<div class="h-72 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
		{:else if session.error && !session.currentQuestion}
			<ErrorCard
				title={filterParam !== 'all' ? 'No matching questions' : 'Unable to load question'}
				message={session.error}
			>
				{#if filterParam !== 'all'}
					<Button
						variant="accent"
						size="sm"
						onclick={() =>
							void navigatePractice(
								buildPracticeHref(examId, { mode: modeParam, id: scopeIdParam, filter: 'all' })
							)}
					>
						Show all questions
					</Button>
				{/if}
				<Button href={resolve('/exams/[id]', { id: examId })} variant="secondary" size="sm">
					Back to overview
				</Button>
			</ErrorCard>
		{:else if session.exam && session.currentQuestion}
			<ScopeBadges badges={scopeBadges} />

			<div class="space-y-5">
				{#if session.currentCaseStudy}
					<CaseStudyPanel caseStudy={session.currentCaseStudy} showVi={headerState.showVi} />
				{/if}
				{#if session.currentSeries}
					{#key session.currentSeries.id}
						<QuestionSeriesPanel series={session.currentSeries} showVi={headerState.showVi} />
					{/key}
				{/if}

				<QuestionCard
					question={session.currentQuestion}
					answer={session.currentAnswer}
					currentPos={session.navMetrics.pos}
					totalInScope={session.totalInScope}
					isFlagged={session.isFlagged}
					submitting={session.submitting}
					showVi={headerState.showVi}
					selectedOptionIds={session.selectedOptionIds}
					mappingAnswer={session.mappingAnswer}
					{requiredChoiceCount}
					{canSubmitInteractive}
					{prevQuestionIndex}
					{nextQuestionIndex}
					{isMockExamLastQuestion}
					error={session.error}
					ontoggleflag={() => void session.toggleFlag(examId)}
					onselectchoice={handleChoiceClick}
					onchangemapping={(next: Record<string, string>) => (session.mappingAnswer = next)}
					onsubmitanswer={() =>
						void session.submitCurrentAnswer(
							examId,
							canSubmitInteractive,
							true,
							activeMockExam?.id ?? null
						)}
					ongoto={(idx: number | null) => void goToQuestion(idx, true)}
					onsubmitmock={() => void handleSubmitMockExamClick()}
				/>

				<QuestionNotesCard {examId} questionId={session.currentQuestion.id} />
			</div>

			{#if showNavigator}
				<QuestionNavigatorDrawer
					navItems={session.navItems}
					currentIndex={session.currentIndex}
					totalInScope={session.totalInScope}
					totalExamQuestions={maxExamQuestionIndex}
					filter={filterParam}
					flaggedCount={isScoped ? session.navMetrics.flagged : session.flaggedCount}
					onclose={() => (showNavigator = false)}
					onselect={(idx: number) => void goToQuestion(idx, Boolean(activeMockExam))}
					onfilter={(next: QuestionFilter) => {
						showNavigator = false;
						if (next !== filterParam) {
							void navigatePractice(
								buildPracticeHref(examId, {
									mode: modeParam,
									id: scopeIdParam,
									filter: next
								})
							);
						}
					}}
					onopenall={(idx: number) => void navigatePractice(buildPracticeHref(examId, { q: idx }))}
				/>
			{/if}

			{#if showSubmitConfirm}
				<SubmitMockConfirmModal
					unansweredCount={mockUnansweredCount}
					showVi={headerState.showVi}
					oncancel={() => (showSubmitConfirm = false)}
					onconfirm={() => void navigateToMockReport()}
				/>
			{/if}
		{/if}
	</section>
{/if}

{#if showResetConfirm}
	<ConfirmModal
		title={`${resetScopeLabel}?`}
		message="This clears submitted answers in this scope. Your review flags will be preserved."
		confirmLabel={resetScopeLabel}
		busy={session.resettingExam}
		error={resetConfirmError}
		oncancel={() => {
			resetConfirmError = null;
			showResetConfirm = false;
		}}
		onconfirm={async () => {
			resetConfirmError = null;
			const ok = await session.resetExam(
				examId,
				modeParam,
				scopeIdParam,
				filterParam,
				questionParam
			);
			if (ok) {
				showResetConfirm = false;
			} else {
				resetConfirmError = session.error ?? 'Failed to reset exam';
			}
		}}
	/>
{/if}
