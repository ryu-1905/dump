export const createMockTimer = () => {
	let enabled = $state(false);
	let running = $state(false);
	let durationSeconds = $state(100 * 60);
	let remainingSeconds = $state(100 * 60);
	let initializedScope = $state<string | null>(null);
	let deadlineMs = 0;

	const syncScope = (scopeKey: string, durationMinutes: number) => {
		const nextDuration = Math.max(1, durationMinutes) * 60;
		durationSeconds = nextDuration;
		if (initializedScope !== scopeKey) {
			initializedScope = scopeKey;
			remainingSeconds = nextDuration;
			enabled = false;
			running = false;
			deadlineMs = 0;
		}
	};

	const toggleEnabled = () => {
		enabled = !enabled;
		running = enabled;
		if (enabled) {
			remainingSeconds = durationSeconds;
			deadlineMs = Date.now() + durationSeconds * 1000;
		} else {
			deadlineMs = 0;
		}
	};

	const toggleRunning = () => {
		if (!enabled) return;
		if (remainingSeconds <= 0) {
			remainingSeconds = durationSeconds;
			running = true;
			deadlineMs = Date.now() + durationSeconds * 1000;
		} else if (running) {
			remainingSeconds = Math.max(0, Math.ceil((deadlineMs - Date.now()) / 1000));
			running = false;
		} else {
			deadlineMs = Date.now() + remainingSeconds * 1000;
			running = true;
		}
	};

	const reset = () => {
		remainingSeconds = durationSeconds;
		running = enabled;
		deadlineMs = enabled ? Date.now() + durationSeconds * 1000 : 0;
	};

	const pause = () => {
		if (!running) return;
		remainingSeconds = Math.max(0, Math.ceil((deadlineMs - Date.now()) / 1000));
		running = false;
	};

	const getElapsedSeconds = (): number | null =>
		enabled ? Math.max(0, durationSeconds - remainingSeconds) : null;

	const tick = () => {
		if (!running || deadlineMs <= 0) return;
		const next = Math.max(0, Math.ceil((deadlineMs - Date.now()) / 1000));
		remainingSeconds = next;
		if (next <= 0) {
			running = false;
		}
	};

	return {
		get enabled() {
			return enabled;
		},
		get running() {
			return running;
		},
		get remainingSeconds() {
			return remainingSeconds;
		},
		syncScope,
		toggleEnabled,
		toggleRunning,
		reset,
		pause,
		getElapsedSeconds,
		tick
	};
};
