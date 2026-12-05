<script lang="ts">
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import type { ExamAnswerRecord, ExamQuestion } from '#lib/types/exam';

	interface Props {
		question: ExamQuestion;
		answer: ExamAnswerRecord | null;
		showVi: boolean;
	}

	let { question, answer, showVi }: Props = $props();
</script>

<div
	class={[
		'rounded-lg border p-4 text-xs leading-relaxed',
		question.questionType === 'simulation'
			? 'border-sky-500/30 bg-sky-500/10 text-sky-200'
			: answer?.isCorrect
				? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-200'
				: 'border-red-500/30 bg-red-500/10 text-red-200'
	]}
>
	<p class="font-semibold">
		{#if question.questionType === 'simulation'}
			Solution Steps
		{:else if answer}
			{answer.isCorrect ? 'Correct!' : 'Incorrect'} ({answer.earnedPoints} / {answer.maxPoints} pts)
		{/if}
	</p>
	<RichHtml html={question.explanation.en} class="mt-1 text-text" />
	{#if showVi && question.explanation.vi && question.explanation.vi !== question.explanation.en}
		<RichHtml html={question.explanation.vi} class="mt-1.5 text-accent/90" />
	{/if}
	{#if question.keywords.en.length > 0}
		<div class="mt-3 border-t border-border/60 pt-2.5">
			<p class="text-[11px] font-semibold tracking-wide text-text-muted uppercase">Keywords</p>
			<div class="mt-1.5 flex flex-wrap gap-1.5">
				{#each question.keywords.en as keyword, idx (`${idx}-${keyword}`)}
					{@const kwVi = question.keywords.vi?.[idx]}
					<span
						class="rounded-md border border-border bg-bg px-2 py-0.5 text-xs font-medium text-text"
					>
						{keyword}
						{#if showVi && kwVi && kwVi !== keyword}
							<span class="text-accent/90">· {kwVi}</span>
						{/if}
					</span>
				{/each}
			</div>
		</div>
	{/if}
</div>
