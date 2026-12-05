<script lang="ts">
	import { resolve } from '$app/paths';
	import BackLink from '#lib/components/ui/BackLink.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import ToggleSwitch from '#lib/components/ui/ToggleSwitch.svelte';
	import { formatDuration } from '#lib/utils/format';

	interface Props {
		examId: string;
		totalQuestions: number | null;
		totalInScope: number;
		answeredCount: number;
		flaggedCount: number;
		isMockExam: boolean;
		timerEnabled: boolean;
		timerRunning: boolean;
		remainingSeconds: number;
		autoSubmitChecked: boolean;
		canResetQuestion: boolean;
		resetQuestionLabel: string;
		resettingExam: boolean;
		resetScopeLabel: string;
		showNavigator: boolean;
		submitting: boolean;
		ontoggletimer: () => void;
		ontogglestart: () => void;
		onresettimer: () => void;
		ontoggleautosubmit: () => void;
		onresetquestion: () => void;
		onresetexam: () => void;
		ontogglenav: () => void;
		onsubmitmock?: () => void;
	}

	let {
		examId,
		totalQuestions,
		totalInScope,
		answeredCount,
		flaggedCount,
		isMockExam,
		timerEnabled,
		timerRunning,
		remainingSeconds,
		autoSubmitChecked,
		canResetQuestion,
		resetQuestionLabel,
		resettingExam,
		resetScopeLabel,
		showNavigator,
		submitting,
		ontoggletimer,
		ontogglestart,
		onresettimer,
		ontoggleautosubmit,
		onresetquestion,
		onresetexam,
		ontogglenav,
		onsubmitmock
	}: Props = $props();

	let formattedTimer = $derived(formatDuration(remainingSeconds));
</script>

<div class="flex flex-wrap items-center justify-between gap-3">
	<BackLink href={resolve('/exams/[id]', { id: examId })} label="Exam overview" />

	{#if totalQuestions !== null}
		<div class="flex flex-wrap items-center gap-3 text-xs text-text-muted">
			{#if isMockExam}
				<div class="flex items-center gap-1.5">
					<Button variant={timerEnabled ? 'accent' : 'surface'} size="sm" onclick={ontoggletimer}>
						<span>⏱</span>
						<span>{timerEnabled ? 'Timer: ON' : 'Timer: OFF'}</span>
					</Button>

					{#if timerEnabled}
						<span
							role="timer"
							aria-live="off"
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
						<Button
							variant="surface"
							size="sm"
							onclick={ontogglestart}
							ariaLabel={timerRunning ? 'Pause timer' : 'Resume timer'}
							title={timerRunning ? 'Pause timer' : 'Resume timer'}
						>
							{timerRunning ? '⏸' : '▶'}
						</Button>
						<Button
							variant="surface"
							size="sm"
							onclick={onresettimer}
							ariaLabel="Reset timer"
							title="Reset timer"
						>
							↺
						</Button>
					{/if}
				</div>
			{/if}

			{#if isMockExam}
				<span
					title="Always enabled during mock exams"
					class="inline-flex items-center gap-1.5 rounded-lg border border-accent/40 bg-accent/15 px-2.5 py-1 font-medium text-accent opacity-80"
				>
					Auto-submit: ON
				</span>
			{:else}
				<ToggleSwitch
					checked={autoSubmitChecked}
					label="Auto-submit"
					ariaLabel="Auto-submit answer on navigation"
					title="Auto-submit answer when clicking Next or Previous"
					ontoggle={ontoggleautosubmit}
				/>
			{/if}

			<span>
				Answered: <strong class="font-medium text-text">{answeredCount}</strong> / {totalQuestions}
			</span>
			<span>
				Flagged: <strong class="font-medium text-amber-300">{flaggedCount}</strong>
			</span>

			{#if canResetQuestion}
				<Button variant="warning" size="sm" disabled={submitting} onclick={onresetquestion}>
					{resetQuestionLabel}
				</Button>
			{/if}

			{#if answeredCount > 0}
				<Button variant="danger" size="sm" disabled={resettingExam} onclick={onresetexam}>
					{resettingExam ? 'Resetting...' : resetScopeLabel}
				</Button>
			{/if}

			{#if isMockExam && onsubmitmock}
				<Button variant="primary" size="sm" disabled={submitting} onclick={onsubmitmock}>
					Submit Mock
				</Button>
			{/if}

			<Button
				variant={showNavigator ? 'accent' : 'surface'}
				size="sm"
				onclick={ontogglenav}
				class="px-3 py-1.5"
			>
				<span>☰</span>
				<span>Questions ({totalInScope})</span>
				{#if flaggedCount > 0}
					<span class="h-1.5 w-1.5 rounded-full bg-amber-400"></span>
				{/if}
			</Button>
		</div>
	{/if}
</div>
