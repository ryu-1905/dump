<script lang="ts">
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import type { AnswerValue, ChoiceSpec } from '#lib/types/exam';
	import { toChoiceIds } from '#lib/utils/practice-answers';

	interface Props {
		spec: ChoiceSpec;
		answerKey: AnswerValue | null;
		selectedIds: readonly string[];
		revealed: boolean;
		disabled: boolean;
		limitReached: boolean;
		showVi: boolean;
		onselect: (optionId: string) => void;
	}

	let { spec, answerKey, selectedIds, revealed, disabled, limitReached, showVi, onselect }: Props =
		$props();

	let expectedChoices = $derived(toChoiceIds(answerKey));
</script>

<div class="space-y-2.5">
	{#each spec.options as option (option.id)}
		{@const isSelected = selectedIds.includes(option.id)}
		{@const isRightOption = expectedChoices.includes(option.id)}
		<button
			type="button"
			disabled={disabled || (!isSelected && limitReached)}
			aria-pressed={isSelected}
			onclick={() => onselect(option.id)}
			class={[
				'flex w-full cursor-pointer items-start gap-3 rounded-lg border p-3.5 text-left text-sm transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50',
				revealed && isRightOption
					? 'border-emerald-500/50 bg-emerald-500/10 text-text'
					: revealed && isSelected && !isRightOption
						? 'border-red-500/50 bg-red-500/10 text-text'
						: isSelected
							? 'border-accent bg-accent/15 text-text'
							: 'border-border bg-bg text-text-muted hover:bg-surface-hover hover:text-text'
			]}
		>
			<span
				class={[
					'flex h-6 w-6 shrink-0 items-center justify-center rounded-md border text-xs font-semibold',
					revealed && isRightOption
						? 'border-emerald-500 bg-emerald-500 text-white'
						: revealed && isSelected && !isRightOption
							? 'border-red-500 bg-red-500 text-white'
							: isSelected
								? 'border-accent bg-accent text-white'
								: 'border-border bg-surface text-text-muted'
				]}
			>
				{option.label}
			</span>
			<div class="pt-0.5 leading-snug">
				<RichHtml html={option.text.en} inline class="block" />
				{#if showVi && option.text.vi && option.text.vi !== option.text.en}
					<RichHtml html={option.text.vi} inline class="mt-1 block text-xs text-accent/90" />
				{/if}
			</div>
		</button>
	{/each}
</div>
