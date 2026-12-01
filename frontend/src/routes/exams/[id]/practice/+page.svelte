<script lang="ts">
	import { onDestroy, untrack } from 'svelte';
	import { goto } from '$app/navigation';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import {
		flagQuestion,
		getExamQuestion,
		resetExamProgress,
		resetQuestionAnswer,
		submitExamAnswer,
		unflagQuestion
	} from '#lib/api/exams';
	import CaseStudyPanel from '#lib/components/practice/CaseStudyPanel.svelte';
	import DragDropQuestion from '#lib/components/practice/DragDropQuestion.svelte';
	import HotspotQuestion from '#lib/components/practice/HotspotQuestion.svelte';
	import QuestionNotesCard from '#lib/components/practice/QuestionNotesCard.svelte';
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import { headerState } from '#lib/state/header.svelte';
	import { splitSeriesNote } from '#lib/utils/series-note';
	import type {
		AnswerValue,
		CaseStudy,
		ChoiceSpec,
		DragDropSpec,
		ExamAnswerRecord,
		ExamDetail,
		ExamQuestion,
		HotspotSpec,
		QuestionFilter,
		QuestionNavItem,
		QuestionType
	} from '#lib/types/exam';

	let examId = $derived(page.params.id ?? '');
	let topicIdParam = $derived(page.url.searchParams.get('topic'));
	let caseStudyParam = $derived(page.url.searchParams.get('case_study'));
	let mockExamParam = $derived(page.url.searchParams.get('mock_exam'));
	let questionTypeParam = $derived.by<QuestionType | null>(() => {
		const raw = page.url.searchParams.get('question_type');
		if (
			raw === 'single_choice' ||
			raw === 'multiple_choice' ||
			raw === 'hotspot' ||
			raw === 'drag_drop' ||
			raw === 'simulation'
		) {
			return raw;
		}
		return null;
	});
	let filterParam = $derived.by<QuestionFilter>(() => {
		const raw = page.url.searchParams.get('filter');
		return raw === 'wrong' || raw === 'flagged' ? raw : 'all';
	});
	let questionParam = $derived.by(() => {
		const raw = page.url.searchParams.get('q');
		if (!raw) return null;
		const parsed = Number(raw);
		return Number.isInteger(parsed) && parsed >= 1 ? parsed : null;
	});

	let exam = $state<ExamDetail | null>(null);
	let currentQuestion = $state<ExamQuestion | null>(null);
	let currentCaseStudy = $state<CaseStudy | null>(null);
	let currentAnswer = $state<ExamAnswerRecord | null>(null);
	let currentIndex = $state(1);
	let totalInScope = $state(0);
	let navItems = $state<QuestionNavItem[]>([]);
	let answeredCount = $state(0);
	let flaggedCount = $state(0);
	let isFlagged = $state(false);
	let selectedOptionIds = $state<string[]>([]);
	let mappingAnswer = $state<Record<string, string>>({});
	let loading = $state(true);
	let submitting = $state(false);
	let resettingQuestion = $state(false);
	let resettingExam = $state(false);
	let flagging = $state(false);
	let showNavigator = $state(false);
	let showSubmitConfirm = $state(false);
	let navSearch = $state('');
	let seriesNoteExpanded = $state(false);
	let error = $state<string | null>(null);

	let timerEnabled = $state(false);
	let timerRunning = $state(false);
	let remainingSeconds = $state(100 * 60);
	let initializedTimerScope = $state<string | null>(null);

	let activeMockExam = $derived(
		mockExamParam ? (exam?.mockExams?.find((m) => m.id === mockExamParam) ?? null) : null
	);
	let timerDurationSeconds = $derived((activeMockExam?.durationMinutes ?? 100) * 60);
	let formattedTimer = $derived.by(() => {
		const mins = Math.floor(remainingSeconds / 60);
		const secs = remainingSeconds % 60;
		return `${String(mins).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
	});

	function toggleTimerEnabled() {
		if (timerEnabled) {
			timerEnabled = false;
			timerRunning = false;
			return;
		}
		remainingSeconds = timerDurationSeconds;
		timerEnabled = true;
		timerRunning = true;
	}

	function toggleTimerRunning() {
		if (!timerEnabled) return;
		if (remainingSeconds <= 0) {
			remainingSeconds = timerDurationSeconds;
			timerRunning = true;
			return;
		}
		timerRunning = !timerRunning;
	}

	function resetTimer() {
		remainingSeconds = timerDurationSeconds;
		timerRunning = timerEnabled;
	}

	let navSearchTrimmed = $derived(navSearch.trim());
	let navSearchNumber = $derived.by(() => {
		if (!navSearchTrimmed) return null;
		const parsed = Number(navSearchTrimmed);
		return Number.isInteger(parsed) && parsed >= 1 ? parsed : null;
	});
	let filteredNavItems = $derived.by(() => {
		if (!navSearchTrimmed) return navItems;
		const exact = navItems.filter((item) => String(item.index) === navSearchTrimmed);
		const partial = navItems.filter(
			(item) =>
				String(item.index) !== navSearchTrimmed &&
				String(item.index).includes(navSearchTrimmed)
		);
		return [...exact, ...partial];
	});
	let canOpenSearchInAll = $derived(
		Boolean(
			exam &&
				navSearchNumber !== null &&
				navSearchNumber >= 1 &&
				navSearchNumber <= exam.totalQuestions &&
				!navItems.some((item) => item.index === navSearchNumber)
		)
	);

	let activeTopic = $derived(
		topicIdParam ? (exam?.topics.find((t) => t.id === topicIdParam) ?? null) : null
	);
	let currentPos = $derived(navItems.findIndex((item) => item.index === currentIndex));
	let prevQuestionIndex = $derived(currentPos > 0 ? navItems[currentPos - 1].index : null);
	let nextQuestionIndex = $derived(
		currentPos >= 0 && currentPos < navItems.length - 1 ? navItems[currentPos + 1].index : null
	);
	let isMockExamLastQuestion = $derived(
		Boolean(activeMockExam) && filterParam === 'all' && nextQuestionIndex === null
	);
	let unansweredCountInScope = $derived(
		navItems.filter((item) => item.status === 'unanswered').length
	);
	let flaggedCountInScope = $derived(navItems.filter((item) => item.isFlagged).length);

	let choiceSpec = $derived(
		currentQuestion &&
			(currentQuestion.questionType === 'single_choice' ||
				currentQuestion.questionType === 'multiple_choice')
			? (currentQuestion.spec as unknown as ChoiceSpec)
			: null
	);
	let hotspotSpec = $derived(
		currentQuestion?.questionType === 'hotspot'
			? (currentQuestion.spec as unknown as HotspotSpec)
			: null
	);
	let dragDropSpec = $derived(
		currentQuestion?.questionType === 'drag_drop'
			? (currentQuestion.spec as unknown as DragDropSpec)
			: null
	);

	let requiredChoiceCount = $derived.by(() => {
		if (!currentQuestion) return 0;
		if (currentQuestion.questionType === 'single_choice') return 1;
		if (currentQuestion.questionType === 'multiple_choice') {
			const specCount = choiceSpec?.requiredCount;
			if (typeof specCount === 'number' && Number.isInteger(specCount) && specCount > 0) {
				return specCount;
			}
			if (Array.isArray(currentQuestion.answerKey) && currentQuestion.answerKey.length > 0) {
				return currentQuestion.answerKey.length;
			}
			return 2;
		}
		return 0;
	});

	let isMultipleChoiceLimitReached = $derived(
		currentQuestion?.questionType === 'multiple_choice' &&
			requiredChoiceCount > 0 &&
			selectedOptionIds.length >= requiredChoiceCount
	);

	let canSubmitInteractive = $derived.by(() => {
		if (!currentQuestion || submitting) return false;
		if (currentQuestion.questionType === 'single_choice') {
			return selectedOptionIds.length === 1;
		}
		if (currentQuestion.questionType === 'multiple_choice') {
			return requiredChoiceCount > 0 && selectedOptionIds.length === requiredChoiceCount;
		}
		if (currentQuestion.questionType === 'hotspot' && hotspotSpec) {
			return hotspotSpec.slots.every((s) => Boolean(mappingAnswer[s.id]));
		}
		if (currentQuestion.questionType === 'drag_drop' && dragDropSpec) {
			return dragDropSpec.targets.every((t) => Boolean(mappingAnswer[t.id]));
		}
		return false;
	});

	let canResetQuestion = $derived(
		Boolean(currentQuestion && currentQuestion.questionType !== 'simulation') &&
			(currentAnswer !== null ||
				selectedOptionIds.length > 0 ||
				Object.keys(mappingAnswer).length > 0)
	);

	let showExplanation = $derived(
		currentQuestion?.questionType === 'simulation' || currentAnswer !== null
	);
	let promptParts = $derived(currentQuestion ? splitSeriesNote(currentQuestion.prompt) : null);
	let promptViParts = $derived(
		currentQuestion?.promptVi ? splitSeriesNote(currentQuestion.promptVi) : null
	);

	let requestToken = 0;

	function questionTypeLabel(type: QuestionType): string {
		switch (type) {
			case 'single_choice':
				return 'Single Choice';
			case 'multiple_choice': {
				return requiredChoiceCount > 0
					? `Multiple Choice (Pick ${requiredChoiceCount})`
					: 'Multiple Choice';
			}
			case 'hotspot':
				return hotspotSpec?.mode === 'yes_no' ? 'Hotspot · Yes/No' : 'Hotspot · Dropdown';
			case 'drag_drop':
				return dragDropSpec?.mode === 'sequence' ? 'Drag & Drop · Order' : 'Drag & Drop · Match';
			case 'simulation':
				return 'Simulation';
		}
	}

	async function loadQuestion(
		id: string,
		topicId: string | null,
		caseStudyId: string | null,
		questionType: QuestionType | null,
		mockExamId: string | null,
		filter: QuestionFilter,
		q: number | null
	) {
		const token = ++requestToken;
		loading = untrack(() => !currentQuestion);
		error = null;

		try {
			const payload = await getExamQuestion(id, {
				topicId,
				caseStudyId,
				questionType,
				mockExamId,
				filter,
				q
			});
			if (token !== requestToken) return;

			exam = payload.exam;
			headerState.examCode = payload.exam.code;

			const timerScopeKey = mockExamId ? `${id}:${mockExamId}` : `${id}:practice`;
			if (untrack(() => initializedTimerScope) !== timerScopeKey) {
				initializedTimerScope = timerScopeKey;
				const matchedMock = mockExamId
					? payload.exam.mockExams?.find((m) => m.id === mockExamId) ?? null
					: null;
				const initialSeconds = (matchedMock?.durationMinutes ?? 100) * 60;
				remainingSeconds = initialSeconds;
				timerEnabled = false;
				timerRunning = false;
			}
			currentQuestion = payload.question;
			seriesNoteExpanded = false;
			currentCaseStudy = payload.caseStudy ?? null;
			currentAnswer = payload.answer;
			currentIndex = payload.currentIndex;
			totalInScope = payload.totalInScope;
			navItems = payload.navItems;
			answeredCount = payload.answeredCount;
			flaggedCount = payload.flaggedCount;
			isFlagged = payload.isFlagged;

			const prevSub = payload.answer?.submittedAnswer;
			selectedOptionIds = Array.isArray(prevSub) ? [...prevSub] : [];
			mappingAnswer = prevSub && !Array.isArray(prevSub) ? { ...prevSub } : {};
		} catch (err) {
			if (token !== requestToken) return;
			error = err instanceof Error ? err.message : 'Failed to load question';
		} finally {
			if (token === requestToken) {
				loading = false;
			}
		}
	}

	function buildPracticeUrl(nextIndex: number | null, nextFilter: QuestionFilter = filterParam) {
		const base = resolve('/exams/[id]/practice', { id: examId });
		const parts: string[] = [];
		if (topicIdParam) parts.push(`topic=${encodeURIComponent(topicIdParam)}`);
		if (caseStudyParam) parts.push(`case_study=${encodeURIComponent(caseStudyParam)}`);
		if (questionTypeParam) parts.push(`question_type=${encodeURIComponent(questionTypeParam)}`);
		if (mockExamParam) parts.push(`mock_exam=${encodeURIComponent(mockExamParam)}`);
		if (nextFilter !== 'all') parts.push(`filter=${encodeURIComponent(nextFilter)}`);
		if (nextIndex !== null) parts.push(`q=${encodeURIComponent(String(nextIndex))}`);
		return parts.length > 0 ? `${base}?${parts.join('&')}` : base;
	}

	function closeNavigator() {
		showNavigator = false;
		navSearch = '';
	}

	async function openQuestionInAll(targetIndex: number) {
		closeNavigator();
		const base = resolve('/exams/[id]/practice', { id: examId });
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(`${base}?q=${encodeURIComponent(String(targetIndex))}`);
	}

	async function handleNavSearchSubmit(event: SubmitEvent) {
		event.preventDefault();
		if (navSearchNumber !== null) {
			const exactItem = navItems.find((item) => item.index === navSearchNumber);
			if (exactItem) {
				closeNavigator();
				await goToQuestion(exactItem.index);
				return;
			}
			if (canOpenSearchInAll) {
				await openQuestionInAll(navSearchNumber);
				return;
			}
		}
		if (filteredNavItems.length === 1) {
			const target = filteredNavItems[0].index;
			closeNavigator();
			await goToQuestion(target);
		}
	}

	async function goToQuestion(nextIndex: number | null) {
		if (!nextIndex || nextIndex === currentIndex) return;
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(buildPracticeUrl(nextIndex));
	}

	async function changeFilter(nextFilter: QuestionFilter) {
		if (nextFilter === filterParam) return;
		// eslint-disable-next-line svelte/no-navigation-without-resolve
		await goto(buildPracticeUrl(null, nextFilter));
	}

	async function submitAnswerPayload(submittedAnswer: AnswerValue) {
		if (!currentQuestion || submitting) return;
		submitting = true;
		error = null;
		try {
			const record = await submitExamAnswer(examId, {
				questionId: currentQuestion.id,
				questionIndex: currentQuestion.index,
				submittedAnswer
			});
			const wasUnanswered = currentAnswer === null;
			currentAnswer = record;
			if (wasUnanswered) {
				answeredCount += 1;
			}
			if (currentPos >= 0) {
				const nextItems = [...navItems];
				nextItems[currentPos] = {
					...nextItems[currentPos],
					status: record.isCorrect ? 'correct' : 'incorrect'
				};
				navItems = nextItems;
			}
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to submit answer';
		} finally {
			submitting = false;
		}
	}

	function handleChoiceClick(optionId: string) {
		if (!currentQuestion || submitting) return;
		if (currentQuestion.questionType === 'single_choice') {
			selectedOptionIds = [optionId];
			return;
		}
		if (currentQuestion.questionType === 'multiple_choice') {
			if (selectedOptionIds.includes(optionId)) {
				selectedOptionIds = selectedOptionIds.filter((id) => id !== optionId);
			} else if (requiredChoiceCount === 0 || selectedOptionIds.length < requiredChoiceCount) {
				selectedOptionIds = [...selectedOptionIds, optionId];
			}
		}
	}

	async function handleCheckAnswer() {
		if (!currentQuestion || !canSubmitInteractive) return;
		if (
			currentQuestion.questionType === 'single_choice' ||
			currentQuestion.questionType === 'multiple_choice'
		) {
			await submitAnswerPayload(selectedOptionIds);
		} else if (
			currentQuestion.questionType === 'hotspot' ||
			currentQuestion.questionType === 'drag_drop'
		) {
			await submitAnswerPayload(mappingAnswer);
		}
	}

	async function toggleFlag() {
		if (!currentQuestion || flagging) return;
		flagging = true;
		error = null;
		try {
			const res = isFlagged
				? await unflagQuestion(examId, currentQuestion.id)
				: await flagQuestion(examId, {
						questionId: currentQuestion.id,
						questionIndex: currentQuestion.index
					});
			const changed = res.isFlagged !== isFlagged;
			isFlagged = res.isFlagged;
			if (changed) {
				flaggedCount = Math.max(0, flaggedCount + (res.isFlagged ? 1 : -1));
			}
			if (currentPos >= 0) {
				const nextItems = [...navItems];
				nextItems[currentPos] = {
					...nextItems[currentPos],
					isFlagged: res.isFlagged
				};
				navItems = nextItems;
			}
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to update review flag';
		} finally {
			flagging = false;
		}
	}

	async function handleResetQuestion() {
		if (!currentQuestion || resettingQuestion || !canResetQuestion) return;
		resettingQuestion = true;
		error = null;
		try {
			const hadSavedAnswer = currentAnswer !== null;
			if (hadSavedAnswer) {
				await resetQuestionAnswer(examId, currentQuestion.id);
				answeredCount = Math.max(0, answeredCount - 1);
			}
			currentAnswer = null;
			selectedOptionIds = [];
			mappingAnswer = {};
			if (currentPos >= 0) {
				const nextItems = [...navItems];
				nextItems[currentPos] = {
					...nextItems[currentPos],
					status: 'unanswered'
				};
				navItems = nextItems;
			}
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to reset question';
		} finally {
			resettingQuestion = false;
		}
	}

	let hasCustomScope = $derived(
		Boolean(topicIdParam || caseStudyParam || questionTypeParam || mockExamParam)
	);
	let resetScopeLabel = $derived(
		activeMockExam ? 'Reset mock exam' : hasCustomScope ? 'Reset section' : 'Reset exam'
	);

	async function navigateToMockReport() {
		if (!activeMockExam) return;
		showSubmitConfirm = false;
		const base = resolve('/exams/[id]/mock-exams/[mockExamId]/report', {
			id: examId,
			mockExamId: activeMockExam.id
		});
		const elapsed = timerEnabled ? Math.max(0, timerDurationSeconds - remainingSeconds) : null;
		const url = elapsed !== null ? `${base}?elapsed=${elapsed}` : base;
		await goto(url);
	}

	function handleSubmitMockExamClick() {
		if (!activeMockExam) return;
		if (unansweredCountInScope > 0 || flaggedCountInScope > 0) {
			showSubmitConfirm = true;
			return;
		}
		void navigateToMockReport();
	}

	async function handleResetExam() {
		if (!examId || resettingExam) return;
		resettingExam = true;
		error = null;
		try {
			await resetExamProgress(examId, {
				topicId: topicIdParam,
				caseStudyId: caseStudyParam,
				questionType: questionTypeParam,
				mockExamId: mockExamParam
			});
			currentAnswer = null;
			selectedOptionIds = [];
			mappingAnswer = {};
			if (mockExamParam && timerEnabled) {
				resetTimer();
			}
			// eslint-disable-next-line svelte/no-navigation-without-resolve
			await goto(buildPracticeUrl(null, 'all'));
			await loadQuestion(
				examId,
				topicIdParam,
				caseStudyParam,
				questionTypeParam,
				mockExamParam,
				'all',
				null
			);
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to reset exam';
		} finally {
			resettingExam = false;
		}
	}

	$effect(() => {
		if (examId) {
			void loadQuestion(
				examId,
				topicIdParam,
				caseStudyParam,
				questionTypeParam,
				mockExamParam,
				filterParam,
				questionParam
			);
		}
	});

	$effect(() => {
		if (!timerEnabled || !timerRunning || remainingSeconds <= 0) return;
		const intervalId = setInterval(() => {
			if (remainingSeconds <= 1) {
				remainingSeconds = 0;
				timerRunning = false;
			} else {
				remainingSeconds -= 1;
			}
		}, 1000);
		return () => clearInterval(intervalId);
	});

	onDestroy(() => {
		headerState.examCode = null;
	});
</script>

<svelte:window
	onkeydown={(e: KeyboardEvent) => {
		if (e.key === 'Escape') {
			if (showSubmitConfirm) showSubmitConfirm = false;
			if (showNavigator) closeNavigator();
		}
	}}
/>

<section class="space-y-6">
	<!-- Top Navigation -->
	<div class="flex flex-wrap items-center justify-between gap-3">
		<a
			href={resolve('/exams/[id]', { id: examId })}
			class="inline-flex items-center gap-1.5 rounded-lg border border-border bg-surface px-3 py-1.5 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text"
		>
			← Exam overview
		</a>

		{#if exam}
			<div class="flex flex-wrap items-center gap-3 text-xs text-text-muted">
				<div class="flex items-center gap-1.5">
					<button
						type="button"
						onclick={toggleTimerEnabled}
						class={[
							'inline-flex items-center gap-1.5 rounded-lg border px-2.5 py-1 font-medium transition-colors',
							timerEnabled
								? 'border-accent/40 bg-accent/15 text-accent'
								: 'border-border bg-surface text-text-muted hover:bg-surface-hover hover:text-text'
						]}
					>
						<span>⏱</span>
						<span>{timerEnabled ? 'Timer: ON' : 'Timer: OFF'}</span>
					</button>

					{#if timerEnabled}
						<span
							class={[
								'rounded-lg border px-2.5 py-1 font-mono font-semibold tabular-nums',
								remainingSeconds === 0
									? 'border-red-500/50 bg-red-500/15 text-red-300'
									: remainingSeconds < 600
										? 'border-amber-500/50 bg-amber-500/15 text-amber-300'
										: 'border-border bg-surface text-text'
							]}
						>
							{remainingSeconds === 0 ? "Time's up" : formattedTimer}
						</span>
						<button
							type="button"
							onclick={toggleTimerRunning}
							aria-label={timerRunning ? 'Pause timer' : 'Resume timer'}
							title={timerRunning ? 'Pause timer' : 'Resume timer'}
							class="rounded-md border border-border bg-surface px-2 py-1 text-text-muted transition-colors hover:bg-surface-hover hover:text-text"
						>
							{timerRunning ? '⏸' : '▶'}
						</button>
						<button
							type="button"
							onclick={resetTimer}
							aria-label="Reset timer"
							title="Reset timer"
							class="rounded-md border border-border bg-surface px-2 py-1 text-text-muted transition-colors hover:bg-surface-hover hover:text-text"
						>
							↺
						</button>
					{/if}
				</div>

				<span>
					Answered: <strong class="font-medium text-text">{answeredCount}</strong> / {exam.totalQuestions}
				</span>
				<span>
					Flagged: <strong class="font-medium text-amber-300">{flaggedCount}</strong>
				</span>
				{#if answeredCount > 0 || flaggedCount > 0}
					<button
						type="button"
						disabled={resettingExam}
						onclick={() => void handleResetExam()}
						class="rounded-md border border-border bg-surface px-2.5 py-1 font-medium text-text-muted transition-colors hover:border-red-500/40 hover:text-red-300 disabled:opacity-50"
					>
						{resettingExam ? 'Resetting...' : resetScopeLabel}
					</button>
				{/if}
				<button
					type="button"
					onclick={() => (showNavigator = !showNavigator)}
					class={[
						'inline-flex items-center gap-1.5 rounded-lg border px-3 py-1.5 font-medium transition-colors',
						showNavigator
							? 'border-accent bg-accent/15 text-accent'
							: 'border-border bg-surface text-text hover:bg-surface-hover'
					]}
				>
					<span>☰</span>
					<span>Questions ({totalInScope})</span>
					{#if flaggedCount > 0}
						<span class="h-1.5 w-1.5 rounded-full bg-amber-400"></span>
					{/if}
				</button>
			</div>
		{/if}
	</div>

	{#if loading}
		<div class="h-72 animate-pulse rounded-xl border border-border bg-surface p-6"></div>
	{:else if error && !exam}
		<div class="rounded-xl border border-red-500/30 bg-red-500/10 p-6 text-sm text-red-300">
			<p class="font-medium">Unable to load exam</p>
			<p class="mt-1 text-xs text-red-300/80">{error}</p>
			{#if filterParam !== 'all'}
				<button
					type="button"
					onclick={() => void changeFilter('all')}
					class="mt-4 mr-2 inline-block rounded-lg border border-accent bg-accent/15 px-3 py-1.5 text-xs font-medium text-accent hover:bg-accent/25"
				>
					Show all questions
				</button>
			{/if}
			<a
				href={resolve('/exams/[id]', { id: examId })}
				class="mt-4 inline-block rounded-lg border border-border bg-bg px-3 py-1.5 text-xs font-medium text-text hover:bg-surface"
			>
				Back to overview
			</a>
		</div>
	{:else if exam && currentQuestion}
		{#if activeTopic || caseStudyParam || questionTypeParam || activeMockExam}
			<div class="flex flex-wrap items-center gap-2">
				{#if activeMockExam}
					<span
						class="inline-flex rounded-full border border-accent/30 bg-accent/15 px-3 py-1 text-xs font-medium text-accent"
					>
						{headerState.showVi && activeMockExam.titleVi
							? activeMockExam.titleVi
							: activeMockExam.title}
					</span>
				{/if}
				{#if activeTopic}
					<span
						class="inline-flex rounded-full border border-accent/30 bg-accent/15 px-3 py-1 text-xs font-medium text-accent"
					>
						{headerState.showVi && activeTopic.nameVi ? activeTopic.nameVi : activeTopic.name}
					</span>
				{/if}
				{#if questionTypeParam}
					<span
						class="inline-flex rounded-full border border-accent/30 bg-accent/15 px-3 py-1 text-xs font-medium text-accent"
					>
						Type: {questionTypeLabel(questionTypeParam)}
					</span>
				{/if}
				{#if caseStudyParam === '__any__'}
					<span
						class="inline-flex rounded-full border border-accent/30 bg-accent/15 px-3 py-1 text-xs font-medium text-accent"
					>
						All Case Studies
					</span>
				{/if}
				{#if currentCaseStudy}
					<span
						class="inline-flex rounded-full border border-border bg-surface px-3 py-1 text-xs font-medium text-text-muted"
					>
						Case Study: {currentCaseStudy.title}
					</span>
				{/if}
			</div>
		{/if}

		<div class="space-y-5">
			{#if currentCaseStudy}
				<CaseStudyPanel caseStudy={currentCaseStudy} showVi={headerState.showVi} />
			{/if}

			<!-- Question Card -->
			<div class="space-y-5 rounded-xl border border-border bg-surface p-6">
				<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
					<div class="flex flex-wrap items-center gap-2.5">
						<span class="text-xs font-semibold tracking-wide text-accent uppercase">
							Question #{currentQuestion.index} ({currentPos + 1} of {totalInScope})
						</span>
						<span
							class="rounded-md border border-border bg-bg px-2 py-0.5 text-[11px] font-medium text-text-muted"
						>
							{questionTypeLabel(currentQuestion.questionType)}
						</span>
						{#if promptParts?.note}
							<span
								class="rounded-md border border-amber-500/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-semibold text-amber-300"
							>
								Series · No Return
							</span>
						{/if}
					</div>

					<button
						type="button"
						disabled={flagging}
						onclick={() => void toggleFlag()}
						class={[
							'inline-flex items-center gap-1.5 rounded-md border px-2.5 py-1 text-xs font-medium transition-colors disabled:opacity-60',
							isFlagged
								? 'border-amber-500/50 bg-amber-500/15 text-amber-300'
								: 'border-border bg-bg text-text-muted hover:bg-surface-hover hover:text-text'
						]}
					>
						<span>{isFlagged ? '⚑' : '⚐'}</span>
						<span>{isFlagged ? 'Marked for review' : 'Mark for review'}</span>
					</button>
				</div>

				{#if promptParts?.note}
					<div
						role="note"
						class="rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-3 text-xs leading-relaxed text-amber-200"
					>
						<div class="flex flex-wrap items-start justify-between gap-2">
							<div class="flex items-start gap-2.5">
								<span class="mt-0.5 text-sm leading-none text-amber-300" aria-hidden="true">⚠</span>
								<div class="space-y-0.5">
									<p class="font-semibold text-amber-300">
										{headerState.showVi
											? 'Câu hỏi theo chuỗi — Không thể quay lại (No Return)'
											: 'Series Question — No Return'}
									</p>
									<p class="text-amber-200/85">
										{headerState.showVi
											? 'Cùng kịch bản nhưng mỗi câu có một giải pháp riêng — hãy chú ý kỹ phần Solution.'
											: 'Same scenario, unique proposed solution — pay close attention to the Solution section.'}
									</p>
								</div>
							</div>
							<button
								type="button"
								aria-expanded={seriesNoteExpanded}
								onclick={() => (seriesNoteExpanded = !seriesNoteExpanded)}
								class="shrink-0 rounded-md border border-amber-500/40 bg-amber-500/15 px-2.5 py-1 text-[11px] font-medium text-amber-200 transition-colors hover:bg-amber-500/25"
							>
								{seriesNoteExpanded
									? headerState.showVi
										? 'Thu gọn'
										: 'Hide note'
									: headerState.showVi
										? 'Xem đầy đủ'
										: 'Full note'}
							</button>
						</div>

						{#if seriesNoteExpanded}
							<div class="mt-2.5 space-y-2 border-t border-amber-500/25 pt-2.5">
								<p class="whitespace-pre-line text-amber-100/90">{promptParts.note}</p>
								{#if headerState.showVi && promptViParts?.note}
									<p class="whitespace-pre-line text-amber-200/80">{promptViParts.note}</p>
								{/if}
							</div>
						{/if}
					</div>
				{/if}

				<RichHtml
					html={promptParts?.body ?? currentQuestion.prompt}
					class="text-sm leading-relaxed text-text sm:text-base"
				/>
				{#if headerState.showVi && currentQuestion.promptVi}
					<RichHtml
						html={promptViParts?.body ?? currentQuestion.promptVi}
						class="rounded-lg border border-accent/20 bg-accent/5 px-3.5 py-2.5 text-sm leading-relaxed text-accent/90"
					/>
				{/if}

				<!-- Question Body by Type -->
				{#if (currentQuestion.questionType === 'single_choice' || currentQuestion.questionType === 'multiple_choice') && choiceSpec}
					{@const expectedChoices = Array.isArray(currentQuestion.answerKey)
						? currentQuestion.answerKey
						: []}
					<div class="space-y-2.5">
						{#each choiceSpec.options as option (option.id)}
							{@const isSelected = selectedOptionIds.includes(option.id)}
							{@const isRevealed = currentAnswer !== null}
							{@const isRightOption = expectedChoices.includes(option.id)}
							{@const isOptionDisabled =
								submitting || (!isSelected && isMultipleChoiceLimitReached)}

							<button
								type="button"
								disabled={isOptionDisabled}
								aria-pressed={isSelected}
								onclick={() => handleChoiceClick(option.id)}
								class={[
									'flex w-full items-start gap-3 rounded-lg border p-3.5 text-left text-sm transition-colors disabled:cursor-not-allowed disabled:opacity-50',
									isRevealed && isRightOption
										? 'border-emerald-500/50 bg-emerald-500/10 text-text'
										: isRevealed && isSelected && !isRightOption
											? 'border-red-500/50 bg-red-500/10 text-text'
											: isSelected
												? 'border-accent bg-accent/15 text-text'
												: 'border-border bg-bg text-text-muted hover:bg-surface-hover hover:text-text'
								]}
							>
								<span
									class={[
										'flex h-6 w-6 shrink-0 items-center justify-center rounded-md border text-xs font-semibold',
										isSelected
											? 'border-accent bg-accent text-white'
											: 'border-border bg-surface text-text-muted'
									]}
								>
									{option.label}
								</span>
								<div class="pt-0.5 leading-snug">
									<RichHtml html={option.text} inline class="block" />
									{#if headerState.showVi && option.textVi}
										<RichHtml
											html={option.textVi}
											inline
											class="mt-1 block text-xs text-accent/90"
										/>
									{/if}
								</div>
							</button>
						{/each}
					</div>

					<div class="flex flex-wrap items-center justify-between gap-2">
						{#if currentQuestion.questionType === 'multiple_choice' && requiredChoiceCount > 0}
							<p
								class={[
									'text-xs font-medium',
									selectedOptionIds.length === requiredChoiceCount
										? 'text-emerald-300'
										: selectedOptionIds.length > 0
											? 'text-amber-300'
											: 'text-text-muted'
								]}
							>
								{#if selectedOptionIds.length < requiredChoiceCount}
									Select exactly {requiredChoiceCount} answers ({selectedOptionIds.length}/{requiredChoiceCount}
									selected)
								{:else}
									{selectedOptionIds.length}/{requiredChoiceCount} selected
								{/if}
							</p>
						{:else}
							<span></span>
						{/if}

						<div class="flex items-center gap-2">
							{#if canResetQuestion}
								<button
									type="button"
									disabled={resettingQuestion || submitting}
									onclick={() => void handleResetQuestion()}
									class="rounded-lg border border-border bg-bg px-3.5 py-2 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text disabled:opacity-40"
								>
									{resettingQuestion ? 'Resetting...' : 'Reset'}
								</button>
							{/if}
							<button
								type="button"
								disabled={!canSubmitInteractive}
								onclick={() => void handleCheckAnswer()}
								class="rounded-lg bg-accent px-4 py-2 text-xs font-semibold text-white transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-40"
							>
								{submitting ? 'Checking...' : 'Check Answer'}
							</button>
						</div>
					</div>
				{:else if currentQuestion.questionType === 'hotspot' && hotspotSpec}
					<HotspotQuestion
						spec={hotspotSpec}
						answerKey={currentQuestion.answerKey && !Array.isArray(currentQuestion.answerKey)
							? currentQuestion.answerKey
							: null}
						value={mappingAnswer}
						revealed={currentAnswer !== null}
						disabled={submitting}
						showVi={headerState.showVi}
						onchange={(next: Record<string, string>) => (mappingAnswer = next)}
					/>
					<div class="flex items-center justify-end gap-2">
						{#if canResetQuestion}
							<button
								type="button"
								disabled={resettingQuestion || submitting}
								onclick={() => void handleResetQuestion()}
								class="rounded-lg border border-border bg-bg px-3.5 py-2 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text disabled:opacity-40"
							>
								{resettingQuestion ? 'Resetting...' : 'Reset'}
							</button>
						{/if}
						<button
							type="button"
							disabled={!canSubmitInteractive}
							onclick={() => void handleCheckAnswer()}
							class="rounded-lg bg-accent px-4 py-2 text-xs font-semibold text-white transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-40"
						>
							{submitting ? 'Checking...' : 'Check Answer'}
						</button>
					</div>
				{:else if currentQuestion.questionType === 'drag_drop' && dragDropSpec}
					<DragDropQuestion
						spec={dragDropSpec}
						answerKey={currentQuestion.answerKey && !Array.isArray(currentQuestion.answerKey)
							? currentQuestion.answerKey
							: null}
						value={mappingAnswer}
						revealed={currentAnswer !== null}
						disabled={submitting}
						showVi={headerState.showVi}
						onchange={(next: Record<string, string>) => (mappingAnswer = next)}
					/>
					<div class="flex items-center justify-end gap-2">
						{#if canResetQuestion}
							<button
								type="button"
								disabled={resettingQuestion || submitting}
								onclick={() => void handleResetQuestion()}
								class="rounded-lg border border-border bg-bg px-3.5 py-2 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text disabled:opacity-40"
							>
								{resettingQuestion ? 'Resetting...' : 'Reset'}
							</button>
						{/if}
						<button
							type="button"
							disabled={!canSubmitInteractive}
							onclick={() => void handleCheckAnswer()}
							class="rounded-lg bg-accent px-4 py-2 text-xs font-semibold text-white transition-opacity hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-40"
						>
							{submitting ? 'Checking...' : 'Check Answer'}
						</button>
					</div>
				{:else if currentQuestion.questionType === 'simulation'}
					<div
						class="rounded-lg border border-sky-500/30 bg-sky-500/10 px-4 py-3 text-xs text-sky-200"
					>
						Simulation task — follow the step-by-step configuration guide below.
					</div>
				{/if}

				{#if error}
					<p class="text-xs text-red-400">{error}</p>
				{/if}

				<!-- Explanation -->
				{#if showExplanation}
					<div
						class={[
							'rounded-lg border p-4 text-xs leading-relaxed',
							currentQuestion.questionType === 'simulation'
								? 'border-sky-500/30 bg-sky-500/10 text-sky-200'
								: currentAnswer?.isCorrect
									? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-200'
									: 'border-red-500/30 bg-red-500/10 text-red-200'
						]}
					>
						<p class="font-semibold">
							{#if currentQuestion.questionType === 'simulation'}
								Solution Steps
							{:else if currentAnswer}
								{currentAnswer.isCorrect ? 'Correct!' : 'Incorrect'} ({currentAnswer.earnedPoints} / {currentAnswer.maxPoints}
								pts)
							{/if}
						</p>
						<RichHtml html={currentQuestion.explanation} class="mt-1 text-text" />
						{#if headerState.showVi && currentQuestion.explanationVi}
							<RichHtml html={currentQuestion.explanationVi} class="mt-1.5 text-accent/90" />
						{/if}
						{#if currentQuestion.keywords && currentQuestion.keywords.length > 0}
							<div class="mt-3 border-t border-border/60 pt-2.5">
								<p class="text-[11px] font-semibold tracking-wide text-text-muted uppercase">
									Keywords
								</p>
								<div class="mt-1.5 flex flex-wrap gap-1.5">
									{#each currentQuestion.keywords as keyword, idx (keyword)}
										<span
											class="rounded-md border border-border bg-bg px-2 py-0.5 text-xs font-medium text-text"
										>
											{keyword}
											{#if headerState.showVi && currentQuestion.keywordsVi?.[idx]}
												<span class="text-accent/90">
													· {currentQuestion.keywordsVi[idx]}
												</span>
											{/if}
										</span>
									{/each}
								</div>
							</div>
						{/if}
					</div>
				{/if}

				<!-- Action Footer -->
				<div class="flex flex-wrap items-center justify-between gap-3 border-t border-border pt-4">
					<button
						type="button"
						disabled={prevQuestionIndex === null}
						onclick={() => void goToQuestion(prevQuestionIndex)}
						class="rounded-lg border border-border bg-bg px-3.5 py-2 text-xs font-medium text-text transition-colors hover:bg-surface-hover disabled:cursor-not-allowed disabled:opacity-40"
					>
						Previous
					</button>

					{#if isMockExamLastQuestion}
						<button
							type="button"
							onclick={handleSubmitMockExamClick}
							class="rounded-lg bg-accent px-4 py-2 text-xs font-semibold text-white transition-colors hover:bg-accent/90"
						>
							{headerState.showVi ? 'Nộp bài' : 'Submit Mock Exam'}
						</button>
					{:else}
						<button
							type="button"
							disabled={nextQuestionIndex === null}
							onclick={() => void goToQuestion(nextQuestionIndex)}
							class="rounded-lg border border-border bg-bg px-3.5 py-2 text-xs font-medium text-text transition-colors hover:bg-surface-hover disabled:cursor-not-allowed disabled:opacity-40"
						>
							Next
						</button>
					{/if}
				</div>
			</div>

			<QuestionNotesCard {examId} questionId={currentQuestion.id} />
		</div>

		<!-- Collapsible Question Navigator Drawer -->
		{#if showNavigator}
			<div
				role="presentation"
				onclick={closeNavigator}
				class="fixed inset-0 z-40 bg-black/50"
			></div>
			<aside
				aria-label="Question navigator"
				class="fixed top-0 right-0 z-50 flex h-full w-80 max-w-[90vw] flex-col gap-4 border-l border-border bg-surface p-5 shadow-2xl"
			>
				<div class="flex items-center justify-between border-b border-border pb-3">
					<h2 class="text-xs font-semibold tracking-wide text-text uppercase">
						Questions ({totalInScope})
					</h2>
					<button
						type="button"
						onclick={closeNavigator}
						class="rounded-md border border-border bg-bg px-2 py-1 text-xs text-text-muted hover:text-text"
						aria-label="Close navigator"
					>
						✕
					</button>
				</div>

				<form onsubmit={handleNavSearchSubmit} class="relative">
					<input
						type="text"
						inputmode="numeric"
						bind:value={navSearch}
						placeholder="Find # (e.g. 15)..."
						aria-label="Search question number"
						class="w-full rounded-lg border border-border bg-bg py-1.5 pr-7 pl-2.5 text-xs text-text placeholder:text-text-muted focus:border-accent focus:outline-none"
					/>
					{#if navSearch}
						<button
							type="button"
							onclick={() => (navSearch = '')}
							aria-label="Clear question search"
							class="absolute top-1/2 right-2 -translate-y-1/2 text-[11px] text-text-muted hover:text-text"
						>
							✕
						</button>
					{/if}
				</form>

				<div class="grid grid-cols-3 gap-1 rounded-lg border border-border bg-bg p-1 text-[11px]">
					<button
						type="button"
						onclick={() => void changeFilter('all')}
						class={[
							'rounded px-2 py-1 font-medium transition-colors',
							filterParam === 'all' ? 'bg-accent text-white' : 'text-text-muted hover:text-text'
						]}
					>
						All
					</button>
					<button
						type="button"
						onclick={() => void changeFilter('flagged')}
						class={[
							'rounded px-2 py-1 font-medium transition-colors',
							filterParam === 'flagged'
								? 'bg-amber-500 text-slate-950'
								: 'text-text-muted hover:text-text'
						]}
					>
						Flag ({flaggedCount})
					</button>
					<button
						type="button"
						onclick={() => void changeFilter('wrong')}
						class={[
							'rounded px-2 py-1 font-medium transition-colors',
							filterParam === 'wrong' ? 'bg-red-500 text-white' : 'text-text-muted hover:text-text'
						]}
					>
						Wrong
					</button>
				</div>

				{#if canOpenSearchInAll && navSearchNumber !== null}
					<button
						type="button"
						onclick={() => void openQuestionInAll(navSearchNumber)}
						class="rounded-lg border border-accent/40 bg-accent/10 px-3 py-2 text-left text-xs font-medium text-accent transition-colors hover:bg-accent/20"
					>
						#{navSearchNumber} is outside current filter — Open #{navSearchNumber} in All →
					</button>
				{/if}

				{#if filteredNavItems.length === 0}
					<p class="py-6 text-center text-xs text-text-muted">
						No matching question numbers in this view.
					</p>
				{:else}
					<div class="grid flex-1 grid-cols-5 content-start gap-1.5 overflow-y-auto pr-1">
						{#each filteredNavItems as item (item.index)}
							{@const isCurrent = item.index === currentIndex}
							{@const isExactMatch = navSearchNumber === item.index}
							<button
								type="button"
								onclick={() => {
									closeNavigator();
									void goToQuestion(item.index);
								}}
								class={[
									'relative flex h-9 items-center justify-center rounded-md border text-xs font-medium transition-colors',
									isExactMatch && !isCurrent ? 'ring-2 ring-accent/70' : '',
									isCurrent
										? 'border-accent bg-accent text-white'
										: item.status === 'correct'
											? 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
											: item.status === 'incorrect'
												? 'border-red-500/40 bg-red-500/15 text-red-300'
												: 'border-border bg-bg text-text-muted hover:bg-surface-hover hover:text-text'
								]}
							>
								{item.index}
								{#if item.isFlagged}
									<span
										class="absolute -top-1 -right-1 h-2 w-2 rounded-full bg-amber-400"
										title="Marked for review"
									></span>
								{/if}
							</button>
						{/each}
					</div>
				{/if}
			</aside>
		{/if}

		{#if showSubmitConfirm}
			<div
				role="presentation"
				onclick={() => (showSubmitConfirm = false)}
				class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
			>
				<div
					role="dialog"
					aria-modal="true"
					aria-labelledby="submit-mock-confirm-title"
					tabindex="-1"
					onclick={(e) => e.stopPropagation()}
					onkeydown={(e) => e.stopPropagation()}
					class="w-full max-w-md space-y-4 rounded-xl border border-border bg-surface p-6 shadow-2xl"
				>
					<h2 id="submit-mock-confirm-title" class="text-base font-semibold text-text">
						{headerState.showVi ? 'Xác nhận nộp bài' : 'Submit Mock Exam?'}
					</h2>
					<p class="text-sm leading-relaxed text-text-muted">
						{#if headerState.showVi}
							{#if unansweredCountInScope > 0 && flaggedCountInScope > 0}
								Bạn còn <strong class="text-text">{unansweredCountInScope}</strong> câu chưa trả lời và
								<strong class="text-amber-300">{flaggedCountInScope}</strong> câu đang đánh dấu. Vẫn nộp bài?
							{:else if unansweredCountInScope > 0}
								Bạn còn <strong class="text-text">{unansweredCountInScope}</strong> câu chưa trả lời. Vẫn nộp bài?
							{:else}
								Bạn còn <strong class="text-amber-300">{flaggedCountInScope}</strong> câu đang đánh dấu. Vẫn nộp bài?
							{/if}
						{:else if unansweredCountInScope > 0 && flaggedCountInScope > 0}
							You still have <strong class="text-text">{unansweredCountInScope}</strong> unanswered
							question(s) and <strong class="text-amber-300">{flaggedCountInScope}</strong> flagged
							question(s). Submit anyway?
						{:else if unansweredCountInScope > 0}
							You still have <strong class="text-text">{unansweredCountInScope}</strong> unanswered
							question(s). Submit anyway?
						{:else}
							You still have <strong class="text-amber-300">{flaggedCountInScope}</strong> flagged
							question(s). Submit anyway?
						{/if}
					</p>
					<div class="flex items-center justify-end gap-2.5 pt-2">
						<button
							type="button"
							onclick={() => (showSubmitConfirm = false)}
							class="rounded-lg border border-border bg-bg px-3.5 py-2 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text"
						>
							{headerState.showVi ? 'Quay lại làm tiếp' : 'Cancel'}
						</button>
						<button
							type="button"
							onclick={() => void navigateToMockReport()}
							class="rounded-lg bg-accent px-4 py-2 text-xs font-semibold text-white transition-colors hover:bg-accent/90"
						>
							{headerState.showVi ? 'Vẫn nộp bài' : 'Submit anyway'}
						</button>
					</div>
				</div>
			</div>
		{/if}
	{/if}
</section>
