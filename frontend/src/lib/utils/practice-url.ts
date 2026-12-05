import { resolve } from '$app/paths';
import { PRACTICE_MODES } from '#lib/utils/practice-answers';
import type { PracticeMode, QuestionFilter } from '#lib/types/exam';

export interface PracticeHrefOptions {
	readonly q?: number | null;
	readonly mode?: PracticeMode | null;
	readonly id?: string | null;
	readonly filter?: QuestionFilter | null;
	readonly view?: 'report' | null;
}

export interface ParsedPracticeQuery {
	readonly q: number | null;
	readonly mode: PracticeMode;
	readonly id: string | null;
	readonly filter: QuestionFilter;
	readonly view: 'report' | null;
}

export const buildPracticeHref = (examId: string, opts: PracticeHrefOptions = {}): string => {
	const base = resolve('/exams/[id]/practice', { id: examId });
	const params = new URLSearchParams();
	if (opts.mode && opts.mode !== 'all') {
		params.set('mode', opts.mode);
		if (opts.id) params.set('id', opts.id);
	}
	if (opts.view === 'report') params.set('view', 'report');
	else if (opts.filter && opts.filter !== 'all') params.set('filter', opts.filter);
	if (opts.q !== undefined && opts.q !== null && opts.q >= 1) {
		params.set('q', String(opts.q));
	}
	const qs = params.toString();
	return qs ? `${base}?${qs}` : base;
};

export const parsePracticeUrl = (url: {
	readonly searchParams: Pick<URLSearchParams, 'get'>;
}): ParsedPracticeQuery => {
	const rawQ = url.searchParams.get('q');
	const parsedQ = rawQ ? Number(rawQ) : NaN;
	const q = Number.isInteger(parsedQ) && parsedQ >= 1 ? parsedQ : null;

	const rawMode = url.searchParams.get('mode');
	const mode: PracticeMode = PRACTICE_MODES.find((m) => m === rawMode) ?? 'all';
	const rawId = url.searchParams.get('id')?.trim() || null;
	const id = mode !== 'all' ? rawId : null;

	const rawFilter = url.searchParams.get('filter');
	const filter: QuestionFilter =
		rawFilter === 'wrong' || rawFilter === 'flagged' ? rawFilter : 'all';

	const view = url.searchParams.get('view') === 'report' ? 'report' : null;
	return { q, mode, id, filter, view };
};
