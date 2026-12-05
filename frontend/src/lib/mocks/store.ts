import type { ExamAnswerRecord, ExamSummary } from '#lib/types/exam';

const MOCK_PROGRESS_KEY = 'dump_mock_progress_v1';

export interface MockProgressEntry {
	readonly lastQuestionIndex: number | null;
	readonly answers: Readonly<Record<string, ExamAnswerRecord>>;
	readonly flags: readonly string[];
}

const isRecord = (v: unknown): v is Record<string, unknown> => typeof v === 'object' && v !== null;

const isAnswerRecord = (v: unknown): v is ExamAnswerRecord =>
	isRecord(v) &&
	typeof v.questionId === 'string' &&
	Array.isArray(v.submittedAnswer) &&
	typeof v.earnedPoints === 'number' &&
	typeof v.maxPoints === 'number' &&
	typeof v.isCorrect === 'boolean';

const parseAnswersMap = (raw: unknown): Record<string, ExamAnswerRecord> => {
	if (!isRecord(raw)) return {};
	const out: Record<string, ExamAnswerRecord> = {};
	for (const [k, v] of Object.entries(raw)) {
		if (isAnswerRecord(v)) out[k] = v;
	}
	return out;
};

const parseEntry = (raw: unknown): MockProgressEntry | null => {
	if (!isRecord(raw)) return null;
	const lastQuestionIndex =
		typeof raw.lastQuestionIndex === 'number' ? raw.lastQuestionIndex : null;
	const answers = parseAnswersMap(raw.answers);
	const flags = Array.isArray(raw.flags)
		? raw.flags.filter((f): f is string => typeof f === 'string')
		: [];
	return { lastQuestionIndex, answers, flags };
};

export const readProgressStore = (): Record<string, MockProgressEntry> => {
	if (typeof window === 'undefined') return {};
	try {
		const raw = window.localStorage.getItem(MOCK_PROGRESS_KEY);
		if (!raw) return {};
		const parsed: unknown = JSON.parse(raw);
		if (!isRecord(parsed)) return {};
		const out: Record<string, MockProgressEntry> = {};
		for (const [k, v] of Object.entries(parsed)) {
			const entry = parseEntry(v);
			if (entry) out[k] = entry;
		}
		return out;
	} catch {
		return {};
	}
};

export const writeProgressStore = (store: Readonly<Record<string, MockProgressEntry>>): void => {
	if (typeof window === 'undefined') return;
	try {
		window.localStorage.setItem(MOCK_PROGRESS_KEY, JSON.stringify(store));
	} catch {
		// Ignore storage quota / privacy mode errors.
	}
};

export const mergeExamWithProgress = (
	exam: ExamSummary,
	entry?: MockProgressEntry
): ExamSummary => {
	if (!entry) return { ...exam };
	return {
		...exam,
		answeredCount: Object.keys(entry.answers).length,
		lastQuestionIndex: entry.lastQuestionIndex
	};
};
