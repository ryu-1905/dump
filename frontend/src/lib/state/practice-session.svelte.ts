import { untrack } from 'svelte';
import { goto } from '$app/navigation';
import {
	flagQuestion,
	getExamQuestion,
	resetExamProgress,
	resetQuestionAnswer,
	submitExamAnswer,
	unflagQuestion
} from '#lib/api/exams';
import { createMockTimer } from '#lib/state/mock-timer.svelte';
import {
	isSameAnswer,
	pairsToRecord,
	recordToPairs,
	toChoiceIds
} from '#lib/utils/practice-answers';
import { buildPracticeHref } from '#lib/utils/practice-url';
import type {
	AnswerValue,
	CaseStudy,
	ExamAnswerRecord,
	ExamDetail,
	ExamQuestion,
	PracticeMode,
	QuestionFilter,
	QuestionNavItem,
	QuestionSeries
} from '#lib/types/exam';

export const AUTO_SUBMIT_STORAGE_KEY = 'dump_auto_submit_on_nav';

export const createPracticeSession = () => {
	let exam = $state.raw<ExamDetail | null>(null);
	let currentQuestion = $state.raw<ExamQuestion | null>(null);
	let currentCaseStudy = $state.raw<CaseStudy | null>(null);
	let currentSeries = $state.raw<QuestionSeries | null>(null);
	let currentAnswer = $state.raw<ExamAnswerRecord | null>(null);
	let navItems = $state.raw<readonly QuestionNavItem[]>([]);
	let currentIndex = $state(1);
	let totalInScope = $state(0);
	let answeredCount = $state(0);
	let flaggedCount = $state(0);
	let isFlagged = $state(false);
	let selectedOptionIds = $state.raw<readonly string[]>([]);
	let mappingAnswer = $state.raw<Readonly<Record<string, string>>>({});
	let loading = $state(true);
	let submitting = $state(false);
	let resettingExam = $state(false);
	let error = $state<string | null>(null);
	let autoSubmitSetting = $state(true);
	let loadedExamId = $state<string | null>(null);

	const timer = createMockTimer();

	let activeController: AbortController | null = null;
	let requestToken = 0;

	const patchExamAnsweredDelta = (
		currentExam: ExamDetail | null,
		question: ExamQuestion,
		activeMockId: string | null,
		delta: 1 | -1
	): ExamDetail | null => {
		if (!currentExam || question.questionType === 'simulation') return currentExam;
		const adjust = (count?: number) => Math.max(0, (count ?? 0) + delta);
		return {
			...currentExam,
			answeredCount: adjust(currentExam.answeredCount),
			topics: currentExam.topics.map((t) =>
				t.id === question.topicId ? { ...t, answeredCount: adjust(t.answeredCount) } : t
			),
			questionTypes: currentExam.questionTypes.map((qt) =>
				qt.questionType === question.questionType
					? { ...qt, answeredCount: adjust(qt.answeredCount) }
					: qt
			),
			caseStudies: currentExam.caseStudies.map((cs) =>
				cs.id === question.caseStudyId ? { ...cs, answeredCount: adjust(cs.answeredCount) } : cs
			),
			questionSeries: currentExam.questionSeries.map((s) =>
				s.id === question.seriesId ? { ...s, answeredCount: adjust(s.answeredCount) } : s
			),
			mockExams: currentExam.mockExams.map((me) =>
				me.id === activeMockId ? { ...me, answeredCount: adjust(me.answeredCount) } : me
			)
		};
	};

	const navMetrics = $derived.by(() => {
		let pos = -1;
		let unanswered = 0;
		let flagged = 0;
		let answered = 0;
		for (let i = 0; i < navItems.length; i++) {
			const item = navItems[i];
			if (item.index === currentIndex) pos = i;
			if (item.status === 'unanswered') unanswered += 1;
			else answered += 1;
			if (item.isFlagged) flagged += 1;
		}
		return { pos, unanswered, flagged, answered };
	});

	const patchCurrentNav = (patch: Partial<QuestionNavItem>) => {
		const pos = navMetrics.pos;
		if (pos >= 0) {
			navItems = navItems.with(pos, { ...navItems[pos], ...patch });
		}
	};

	const hydrateAutoSubmit = () => {
		try {
			autoSubmitSetting = window.localStorage.getItem(AUTO_SUBMIT_STORAGE_KEY) !== 'false';
		} catch {
			autoSubmitSetting = true;
		}
	};

	const toggleAutoSubmit = (isMockExam: boolean) => {
		if (isMockExam) return;
		autoSubmitSetting = !autoSubmitSetting;
		try {
			window.localStorage.setItem(AUTO_SUBMIT_STORAGE_KEY, String(autoSubmitSetting));
		} catch {
			// Ignore storage errors.
		}
	};

	const loadQuestion = async (
		id: string,
		mode: PracticeMode,
		scopeId: string | null,
		filter: QuestionFilter,
		q: number | null
	) => {
		activeController?.abort();
		const controller = new AbortController();
		activeController = controller;
		const token = ++requestToken;

		const isExamSwitch = untrack(() => loadedExamId !== id);
		if (isExamSwitch) {
			exam = null;
			currentQuestion = null;
			currentCaseStudy = null;
			currentSeries = null;
			currentAnswer = null;
			navItems = [];
			loadedExamId = id;
		}
		loading = untrack(() => isExamSwitch || !currentQuestion);
		submitting = false;
		error = null;

		try {
			const payload = await getExamQuestion(
				id,
				{ mode, id: scopeId, filter, q },
				controller.signal
			);
			if (token !== requestToken) return;

			exam = payload.exam;
			const mockExamId = mode === 'mock' ? scopeId : null;
			const timerScopeKey = mockExamId ? `${id}:${mockExamId}` : `${id}:practice`;
			const matchedMock = mockExamId
				? (payload.exam.mockExams.find((m) => m.id === mockExamId) ?? null)
				: null;
			timer.syncScope(timerScopeKey, matchedMock?.durationMinutes ?? 100);

			currentQuestion = payload.question;
			currentCaseStudy = payload.caseStudy ?? null;
			currentSeries = payload.questionSeries ?? null;
			currentAnswer = payload.answer;
			currentIndex = payload.currentIndex;
			totalInScope = payload.totalInScope;
			navItems = payload.navItems;
			answeredCount = payload.answeredCount;
			flaggedCount = payload.flaggedCount;
			isFlagged = payload.isFlagged;

			const prevSub = payload.answer?.submittedAnswer;
			selectedOptionIds = toChoiceIds(prevSub);
			mappingAnswer = pairsToRecord(prevSub);
		} catch (err) {
			if (token !== requestToken || controller.signal.aborted) return;
			// Clear stale question so recovery UI (e.g., empty wrong/flagged filter) is reachable.
			currentQuestion = null;
			currentCaseStudy = null;
			currentSeries = null;
			currentAnswer = null;
			navItems = [];
			totalInScope = 0;
			error = err instanceof Error ? err.message : 'Failed to load question';
		} finally {
			if (token === requestToken) loading = false;
		}
	};

	const submitCurrentAnswer = async (
		examId: string,
		canSubmitInteractive: boolean,
		force = false,
		activeMockId: string | null = null
	): Promise<boolean> => {
		const target = currentQuestion;
		if (!target || !canSubmitInteractive) return true;
		const submittedAnswer: AnswerValue =
			target.questionType === 'single_choice' || target.questionType === 'multiple_choice'
				? [...selectedOptionIds]
				: recordToPairs(mappingAnswer);
		if (
			!force &&
			currentAnswer &&
			isSameAnswer(target.questionType, currentAnswer.submittedAnswer, submittedAnswer)
		) {
			return true;
		}

		const token = requestToken;
		submitting = true;
		error = null;
		try {
			const record = await submitExamAnswer(examId, {
				questionId: target.id,
				submittedAnswer
			});
			if (token !== requestToken || currentQuestion?.id !== target.id) return false;
			if (currentAnswer === null) {
				answeredCount += 1;
				exam = patchExamAnsweredDelta(exam, target, activeMockId, 1);
			}
			currentAnswer = record;
			patchCurrentNav({ status: record.isCorrect ? 'correct' : 'incorrect' });
			return true;
		} catch (err) {
			if (token === requestToken && currentQuestion?.id === target.id) {
				error = err instanceof Error ? err.message : 'Failed to submit answer';
			}
			return false;
		} finally {
			if (token === requestToken) submitting = false;
		}
	};

	const toggleFlag = async (examId: string) => {
		const target = currentQuestion;
		if (!target) return;
		const token = requestToken;
		error = null;
		try {
			const res = isFlagged
				? await unflagQuestion(examId, target.id)
				: await flagQuestion(examId, target.id);
			if (token !== requestToken || currentQuestion?.id !== target.id) return;
			if (res.isFlagged !== isFlagged) {
				flaggedCount = Math.max(0, flaggedCount + (res.isFlagged ? 1 : -1));
			}
			isFlagged = res.isFlagged;
			patchCurrentNav({ isFlagged: res.isFlagged });
		} catch (err) {
			if (token === requestToken && currentQuestion?.id === target.id) {
				error = err instanceof Error ? err.message : 'Failed to update review flag';
			}
		}
	};

	const resetQuestion = async (
		examId: string,
		canReset: boolean,
		activeMockId: string | null = null
	) => {
		const target = currentQuestion;
		if (!target || !canReset) return;
		const token = requestToken;
		error = null;
		try {
			if (currentAnswer !== null) {
				await resetQuestionAnswer(examId, target.id);
				if (token !== requestToken || currentQuestion?.id !== target.id) return;
				answeredCount = Math.max(0, answeredCount - 1);
				exam = patchExamAnsweredDelta(exam, target, activeMockId, -1);
			}
			currentAnswer = null;
			selectedOptionIds = [];
			mappingAnswer = {};
			patchCurrentNav({ status: 'unanswered' });
		} catch (err) {
			if (token === requestToken && currentQuestion?.id === target.id) {
				error = err instanceof Error ? err.message : 'Failed to reset question';
			}
		}
	};

	const resetExam = async (
		examId: string,
		mode: PracticeMode,
		scopeId: string | null,
		filter: QuestionFilter,
		q: number | null
	) => {
		if (!examId || resettingExam) return;
		resettingExam = true;
		error = null;
		try {
			await resetExamProgress(examId, { mode, id: scopeId });
			currentAnswer = null;
			selectedOptionIds = [];
			mappingAnswer = {};
			if (mode === 'mock' && timer.enabled) timer.reset();

			if (filter === 'all' && q === null) {
				await loadQuestion(examId, mode, scopeId, 'all', null);
			} else {
				const targetHref = buildPracticeHref(examId, { mode, id: scopeId, filter: 'all', q: null });
				// eslint-disable-next-line svelte/no-navigation-without-resolve
				await goto(targetHref);
			}
			return true;
		} catch (err) {
			error = err instanceof Error ? err.message : 'Failed to reset exam';
			return false;
		} finally {
			resettingExam = false;
		}
	};

	const abort = () => {
		activeController?.abort();
	};

	return {
		timer,
		get exam() {
			return exam;
		},
		get currentQuestion() {
			return currentQuestion;
		},
		get currentCaseStudy() {
			return currentCaseStudy;
		},
		get currentSeries() {
			return currentSeries;
		},
		get currentAnswer() {
			return currentAnswer;
		},
		get navItems() {
			return navItems;
		},
		get navMetrics() {
			return navMetrics;
		},
		get currentIndex() {
			return currentIndex;
		},
		get totalInScope() {
			return totalInScope;
		},
		get answeredCount() {
			return answeredCount;
		},
		get flaggedCount() {
			return flaggedCount;
		},
		get isFlagged() {
			return isFlagged;
		},
		get selectedOptionIds() {
			return selectedOptionIds;
		},
		set selectedOptionIds(next: readonly string[]) {
			selectedOptionIds = next;
		},
		get mappingAnswer() {
			return mappingAnswer;
		},
		set mappingAnswer(next: Readonly<Record<string, string>>) {
			mappingAnswer = next;
		},
		get loading() {
			return loading;
		},
		get submitting() {
			return submitting;
		},
		get resettingExam() {
			return resettingExam;
		},
		get error() {
			return error;
		},
		get autoSubmitSetting() {
			return autoSubmitSetting;
		},
		set autoSubmitSetting(val: boolean) {
			autoSubmitSetting = val;
		},
		hydrateAutoSubmit,
		toggleAutoSubmit,
		loadQuestion,
		submitCurrentAnswer,
		toggleFlag,
		resetQuestion,
		resetExam,
		abort
	};
};
