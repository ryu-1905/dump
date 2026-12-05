<script lang="ts">
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import type { HotspotSpec } from '#lib/types/exam';

	interface Props {
		spec: HotspotSpec;
		answerKey: Readonly<Record<string, string>> | null;
		value: Readonly<Record<string, string>>;
		revealed: boolean;
		disabled: boolean;
		showVi: boolean;
		onchange: (next: Record<string, string>) => void;
	}

	let { spec, answerKey, value, revealed, disabled, showVi, onchange }: Props = $props();

	const stripTags = (html: string): string =>
		html
			.replace(/<[^>]*>/g, ' ')
			.replace(/\s+/g, ' ')
			.trim();

	const setSlotValue = (slotId: string, choiceId: string) => {
		if (disabled) return;
		onchange({ ...value, [slotId]: choiceId });
	};
</script>

<div class="space-y-3">
	<div
		class="flex items-center justify-between text-xs font-semibold tracking-wide text-text-muted uppercase"
	>
		<span>Answer Area</span>
		<span>{spec.mode === 'yes_no' ? 'Select Yes or No' : 'Select from dropdown'}</span>
	</div>

	<div class="divide-y divide-border overflow-hidden rounded-lg border border-border bg-bg">
		{#each spec.slots as slot (slot.id)}
			{@const selectedId = value[slot.id] ?? ''}
			{@const expectedId = answerKey?.[slot.id] ?? null}
			{@const isSlotCorrect = revealed && expectedId !== null && selectedId === expectedId}
			{@const isSlotWrong = revealed && expectedId !== null && selectedId !== expectedId}
			{@const expectedChoice = expectedId
				? (slot.choices.find((c) => c.id === expectedId) ?? null)
				: null}

			<div
				class={[
					'flex flex-col gap-3 p-3.5 sm:flex-row sm:items-center sm:justify-between',
					isSlotCorrect ? 'bg-emerald-500/10' : isSlotWrong ? 'bg-red-500/10' : ''
				]}
			>
				<div class="min-w-0 flex-1 space-y-1">
					<RichHtml html={slot.label.en} inline class="block text-sm font-medium text-text" />
					{#if showVi && slot.label.vi && slot.label.vi !== slot.label.en}
						<RichHtml html={slot.label.vi} inline class="block text-xs text-accent/90" />
					{/if}
					{#if isSlotWrong && expectedChoice}
						<div class="flex flex-wrap items-baseline gap-1 text-xs font-medium text-emerald-300">
							<span>Correct answer:</span>
							<RichHtml html={expectedChoice.text.en} inline class="text-xs text-emerald-300" />
							{#if showVi && expectedChoice.text.vi && expectedChoice.text.vi !== expectedChoice.text.en}
								<span class="text-emerald-300/80">
									(<RichHtml html={expectedChoice.text.vi} inline class="text-xs" />)
								</span>
							{/if}
						</div>
					{/if}
				</div>

				{#if spec.mode === 'yes_no'}
					<div
						role="radiogroup"
						aria-label={stripTags(slot.label.en)}
						class="flex shrink-0 items-center gap-2"
					>
						{#each slot.choices as choice (choice.id)}
							{@const active = selectedId === choice.id}
							<button
								type="button"
								role="radio"
								aria-checked={active}
								{disabled}
								onclick={() => setSlotValue(slot.id, choice.id)}
								class={[
									'min-w-16 cursor-pointer rounded-md border px-3 py-1.5 text-xs font-semibold transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none disabled:opacity-60',
									active
										? 'border-accent bg-accent text-white'
										: 'border-border bg-surface text-text-muted hover:bg-surface-hover hover:text-text'
								]}
							>
								<RichHtml html={choice.text.en} inline />
								{#if showVi && choice.text.vi && choice.text.vi !== choice.text.en}
									<span> · <RichHtml html={choice.text.vi} inline /></span>
								{/if}
							</button>
						{/each}
					</div>
				{:else}
					<div class="shrink-0 sm:w-64">
						<select
							{disabled}
							value={selectedId}
							onchange={(e) => setSlotValue(slot.id, e.currentTarget.value)}
							aria-label={stripTags(slot.label.en)}
							class={[
								'w-full rounded-md border bg-surface px-3 py-2 text-sm text-text focus:border-accent focus:outline-none disabled:opacity-60',
								isSlotCorrect
									? 'border-emerald-500/60'
									: isSlotWrong
										? 'border-red-500/60'
										: 'border-border'
							]}
						>
							<option value="" disabled>-- Select an option --</option>
							{#each slot.choices as choice (choice.id)}
								<option value={choice.id}>
									{showVi && choice.text.vi && choice.text.vi !== choice.text.en
										? `${stripTags(choice.text.en)} (${stripTags(choice.text.vi)})`
										: stripTags(choice.text.en)}
								</option>
							{/each}
						</select>
					</div>
				{/if}
			</div>
		{/each}
	</div>
</div>
