import type { DragDropSpec } from '#lib/types/exam';

export const placePoolItemInTarget = (
	current: Readonly<Record<string, string>>,
	targetId: string,
	poolId: string,
	reusable: boolean
): Record<string, string> => {
	const next = { ...current };
	if (!reusable) {
		for (const [key, val] of Object.entries(next)) {
			if (val === poolId) delete next[key];
		}
	}
	next[targetId] = poolId;
	return next;
};

export const removeTargetValue = (
	current: Readonly<Record<string, string>>,
	targetId: string
): Record<string, string> => {
	const next = { ...current };
	delete next[targetId];
	return next;
};

export const swapSequenceTargets = (
	current: Readonly<Record<string, string>>,
	targets: DragDropSpec['targets'],
	index: number,
	delta: -1 | 1
): Record<string, string> | null => {
	const nextIdx = index + delta;
	if (nextIdx < 0 || nextIdx >= targets.length) return null;
	const curId = targets[index].id;
	const otherId = targets[nextIdx].id;
	const next = { ...current };
	const curVal = next[curId];
	const otherVal = next[otherId];
	if (otherVal !== undefined) next[curId] = otherVal;
	else delete next[curId];
	if (curVal !== undefined) next[otherId] = curVal;
	else delete next[otherId];
	return next;
};
