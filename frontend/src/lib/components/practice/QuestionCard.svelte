<script lang="ts">
	import ChoiceQuestion from '#lib/components/practice/ChoiceQuestion.svelte';
	import DragDropQuestion from '#lib/components/practice/DragDropQuestion.svelte';
	import HotspotQuestion from '#lib/components/practice/HotspotQuestion.svelte';
	import QuestionExplanation from '#lib/components/practice/QuestionExplanation.svelte';
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import SeriesNoteBanner from '#lib/components/practice/SeriesNoteBanner.svelte';
	import Button from '#lib/components/ui/Button.svelte';
	import { pairsToRecord, questionTypeLabel } from '#lib/utils/practice-answers';
	import { splitSeriesNote } from '#lib/utils/series-note';
	import type { ExamAnswerRecord, ExamQuestion } from '#lib/types/exam';

	interface Props {
		question: ExamQuestion;
		answer: ExamAnswerRecord | null;
		currentPos: number;
		totalInScope: number;
		isFlagged: boolean;
		submitting: boolean;
		showVi: boolean;
		selectedOptionIds: readonly string[];
		mappingAnswer: Readonly<Record<string, string>>;
		requiredChoiceCount: number;
		canSubmitInteractive: boolean;
		prevQuestionIndex: number | null;
		nextQuestionIndex: number | null;
		isMockExamLastQuestion: boolean;
		error: string | null;
		ontoggleflag: () => void;
		onselectchoice: (optionId: string) => void;
		onchangemapping: (next: Record<string, string>) => void;
		onsubmitanswer: () => void;
		ongoto: (index: number | null) => void;
		onsubmitmock: () => void;
	}

	let {
		question,
		answer,
		currentPos,
		totalInScope,
		isFlagged,
		submitting,
		showVi,
		selectedOptionIds,
		mappingAnswer,
		requiredChoiceCount,
		canSubmitInteractive,
		prevQuestionIndex,
		nextQuestionIndex,
		isMockExamLastQuestion,
		error,
		ontoggleflag,
		onselectchoice,
		onchangemapping,
		onsubmitanswer,
		ongoto,
		onsubmitmock
	}: Props = $props();

	let seriesNoteExpanded = $state(false);

	$effect(() => {
		void question.id;
		seriesNoteExpanded = false;
	});

	let promptParts = $derived(splitSeriesNote(question.prompt.en));
	let promptViParts = $derived(question.prompt.vi ? splitSeriesNote(question.prompt.vi) : null);
	let expectedMapping = $derived(question.answerKey ? pairsToRecord(question.answerKey) : null);
	let isMultipleChoiceLimitReached = $derived(
		question.questionType === 'multiple_choice' &&
			requiredChoiceCount > 0 &&
			selectedOptionIds.length >= requiredChoiceCount
	);
	let showExplanation = $derived(question.questionType === 'simulation' || answer !== null);
	let positionLabel = $derived(
		currentPos >= 0 ? `(${currentPos + 1} of ${totalInScope})` : `(of ${totalInScope})`
	);
</script>

<div class="space-y-5 rounded-xl border border-border bg-surface p-6">
	<div class="flex flex-wrap items-center justify-between gap-2 border-b border-border pb-3">
		<div class="flex flex-wrap items-center gap-2.5">
			<span class="text-xs font-semibold tracking-wide text-accent uppercase">
				Question #{question.index}
				{positionLabel}
			</span>
			<span
				class="rounded-md border border-border bg-bg px-2 py-0.5 text-[11px] font-medium text-text-muted"
			>
				{questionTypeLabel(
					question.questionType,
					requiredChoiceCount,
					question.questionType === 'hotspot' ? question.spec.mode : undefined,
					question.questionType === 'drag_drop' ? question.spec.mode : undefined
				)}
			</span>
			{#if question.seriesId || promptParts.note}
				<span
					class="rounded-md border border-amber-500/40 bg-amber-500/15 px-2 py-0.5 text-[11px] font-semibold text-amber-300"
				>
					Series · No Return
				</span>
			{/if}
		</div>

		<Button
			variant={isFlagged ? 'warning' : 'secondary'}
			size="sm"
			ariaPressed={isFlagged}
			onclick={ontoggleflag}
		>
			<span>{isFlagged ? '⚑' : '⚐'}</span>
			<span>{isFlagged ? 'Marked for review' : 'Mark for review'}</span>
		</Button>
	</div>

	{#if promptParts.note}
		<SeriesNoteBanner
			noteEn={promptParts.note}
			noteVi={promptViParts?.note}
			{showVi}
			expanded={seriesNoteExpanded}
			ontoggle={() => (seriesNoteExpanded = !seriesNoteExpanded)}
		/>
	{/if}

	<RichHtml html={promptParts.body} class="text-sm leading-relaxed text-text sm:text-base" />
	{#if showVi && question.prompt.vi}
		<RichHtml
			html={promptViParts?.body ?? question.prompt.vi}
			class="rounded-lg border border-accent/20 bg-accent/5 px-3.5 py-2.5 text-sm leading-relaxed text-accent/90"
		/>
	{/if}

	{#key question.id}
		{#if question.questionType === 'single_choice' || question.questionType === 'multiple_choice'}
			<ChoiceQuestion
				spec={question.spec}
				answerKey={question.answerKey}
				selectedIds={selectedOptionIds}
				revealed={answer !== null}
				disabled={submitting}
				limitReached={isMultipleChoiceLimitReached}
				{showVi}
				onselect={onselectchoice}
			/>
		{:else if question.questionType === 'hotspot'}
			<HotspotQuestion
				spec={question.spec}
				answerKey={expectedMapping}
				value={mappingAnswer}
				revealed={answer !== null}
				disabled={submitting}
				{showVi}
				onchange={onchangemapping}
			/>
		{:else if question.questionType === 'drag_drop'}
			<DragDropQuestion
				spec={question.spec}
				answerKey={expectedMapping}
				value={mappingAnswer}
				revealed={answer !== null}
				disabled={submitting}
				{showVi}
				onchange={onchangemapping}
			/>
		{:else if question.questionType === 'simulation'}
			<div class="rounded-lg border border-sky-500/30 bg-sky-500/10 px-4 py-3 text-xs text-sky-200">
				Simulation task — follow the step-by-step configuration guide below.
			</div>
		{/if}
	{/key}

	{#if question.questionType !== 'simulation'}
		<div class="flex flex-wrap items-center justify-between gap-2">
			{#if question.questionType === 'multiple_choice' && requiredChoiceCount > 0}
				<p
					class={[
						'text-xs font-medium',
						selectedOptionIds.length === requiredChoiceCount
							? 'text-emerald-300'
							: 'text-text-muted'
					]}
				>
					Selected {selectedOptionIds.length} / {requiredChoiceCount}
					{#if selectedOptionIds.length === requiredChoiceCount}
						· Limit reached (unselect one to change)
					{/if}
				</p>
			{:else}
				<span></span>
			{/if}

			<Button variant="primary" disabled={!canSubmitInteractive} onclick={onsubmitanswer}>
				{submitting ? 'Checking...' : 'Check Answer'}
			</Button>
		</div>
	{/if}

	{#if error}
		<p role="alert" class="text-xs text-red-400">{error}</p>
	{/if}

	{#if showExplanation}
		<QuestionExplanation {question} {answer} {showVi} />
	{/if}

	<div class="flex flex-wrap items-center justify-between gap-3 border-t border-border pt-4">
		<Button
			variant="secondary"
			disabled={prevQuestionIndex === null || submitting}
			onclick={() => ongoto(prevQuestionIndex)}
		>
			Previous
		</Button>

		{#if isMockExamLastQuestion}
			<Button variant="primary" disabled={submitting} onclick={onsubmitmock}>
				{showVi ? 'Nộp bài' : 'Submit Mock Exam'}
			</Button>
		{:else}
			<Button
				variant="secondary"
				disabled={nextQuestionIndex === null || submitting}
				onclick={() => ongoto(nextQuestionIndex)}
			>
				Next
			</Button>
		{/if}
	</div>
</div>
