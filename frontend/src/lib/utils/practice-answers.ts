import type {
	AnswerValue,
	DragDropSpec,
	HotspotSpec,
	PracticeMode,
	QuestionType
} from '#lib/types/exam';

export const PRACTICE_MODES: readonly PracticeMode[] = [
	'topic',
	'case_study',
	'series',
	'question_type',
	'mock'
];

export const QUESTION_TYPES: readonly QuestionType[] = [
	'single_choice',
	'multiple_choice',
	'hotspot',
	'drag_drop',
	'simulation'
];

export const QUESTION_TYPE_LABELS: Readonly<Record<QuestionType, string>> = {
	single_choice: 'Single Choice',
	multiple_choice: 'Multiple Choice',
	hotspot: 'Hotspot (Yes/No & Dropdown)',
	drag_drop: 'Drag & Drop',
	simulation: 'Simulation'
};

export const toChoiceIds = (val: AnswerValue | null | undefined): string[] =>
	Array.isArray(val) && val.every((x): x is string => typeof x === 'string') ? [...val] : [];

export const pairsToRecord = (val: AnswerValue | null | undefined): Record<string, string> => {
	if (!Array.isArray(val)) return {};
	const acc: Record<string, string> = {};
	for (const entry of val) {
		if (entry && typeof entry === 'object' && !Array.isArray(entry)) Object.assign(acc, entry);
	}
	return acc;
};

export const recordToPairs = (map: Readonly<Record<string, string>>): Record<string, string>[] =>
	Object.entries(map).map(([k, v]) => ({ [k]: v }));

export const isSameAnswer = (
	type: QuestionType,
	saved: AnswerValue,
	draft: AnswerValue
): boolean => {
	if (type === 'single_choice' || type === 'multiple_choice') {
		const a = toChoiceIds(saved).toSorted();
		const b = toChoiceIds(draft).toSorted();
		return a.length === b.length && a.every((v, i) => v === b[i]);
	}
	const a = pairsToRecord(saved);
	const b = pairsToRecord(draft);
	const keysA = Object.keys(a);
	return keysA.length === Object.keys(b).length && keysA.every((k) => a[k] === b[k]);
};

export const questionTypeLabel = (
	type: QuestionType,
	requiredChoiceCount: number,
	hotspotMode?: HotspotSpec['mode'],
	dragDropMode?: DragDropSpec['mode']
): string => {
	switch (type) {
		case 'single_choice':
			return 'Single Choice';
		case 'multiple_choice':
			return requiredChoiceCount > 0
				? `Multiple Choice (Pick ${requiredChoiceCount})`
				: 'Multiple Choice';
		case 'hotspot':
			return hotspotMode === 'yes_no' ? 'Hotspot · Yes/No' : 'Hotspot · Dropdown';
		case 'drag_drop':
			return dragDropMode === 'sequence' ? 'Drag & Drop · Order' : 'Drag & Drop · Match';
		case 'simulation':
			return 'Simulation';
	}
};
