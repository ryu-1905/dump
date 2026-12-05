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

	let openSlotId = $state<string | null>(null);

	const stripTags = (html: string): string =>
		html
			.replace(/<[^>]*>/g, ' ')
			.replace(/\s+/g, ' ')
			.trim();

	const setSlotValue = (slotId: string, choiceId: string) => {
		if (disabled) return;
		onchange({ ...value, [slotId]: choiceId });
	};

	const toggleDropdown = (slotId: string) => {
		if (disabled) return;
		openSlotId = openSlotId === slotId ? null : slotId;
	};

	const selectDropdownChoice = (slotId: string, choiceId: string) => {
		setSlotValue(slotId, choiceId);
		openSlotId = null;
	};

	const handleWindowClick = (e: MouseEvent) => {
		if (!openSlotId) return;
		if (!(e.target instanceof Element) || !e.target.closest('[data-hotspot-dropdown]')) {
			openSlotId = null;
		}
	};

	const handleWindowKeydown = (e: KeyboardEvent) => {
		if (e.key === 'Escape' && openSlotId) openSlotId = null;
	};
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<div class="space-y-3">
	<div
		class="flex items-center justify-between text-xs font-semibold tracking-wide text-text-muted uppercase"
	>
		<span>Answer Area</span>
		<span>{spec.mode === 'yes_no' ? 'Select Yes or No' : 'Select from dropdown'}</span>
	</div>

	<div class="divide-y divide-border rounded-lg border border-border bg-bg">
		{#each spec.slots as slot (slot.id)}
			{@const selectedId = value[slot.id] ?? ''}
			{@const expectedId = answerKey?.[slot.id] ?? null}
			{@const isSlotCorrect = revealed && expectedId !== null && selectedId === expectedId}
			{@const isSlotWrong = revealed && expectedId !== null && selectedId !== expectedId}
			{@const expectedChoice = expectedId
				? (slot.choices.find((c) => c.id === expectedId) ?? null)
				: null}
			{@const selectedChoice = selectedId
				? (slot.choices.find((c) => c.id === selectedId) ?? null)
				: null}
			{@const isOpen = openSlotId === slot.id && !disabled}

			<div
				class={[
					'flex flex-col gap-3 p-3.5 first:rounded-t-lg last:rounded-b-lg sm:flex-row sm:items-center sm:justify-between',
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
					<div class="relative shrink-0 sm:w-72" data-hotspot-dropdown>
						<button
							type="button"
							aria-haspopup="listbox"
							aria-expanded={isOpen}
							aria-label={stripTags(slot.label.en)}
							{disabled}
							onclick={() => toggleDropdown(slot.id)}
							class={[
								'flex w-full cursor-pointer items-center justify-between gap-2 rounded-md border bg-surface px-3 py-2 text-left text-sm text-text transition-colors hover:bg-surface-hover focus-visible:border-accent focus-visible:ring-2 focus-visible:ring-accent/40 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-60',
								isSlotCorrect
									? 'border-emerald-500/60'
									: isSlotWrong
										? 'border-red-500/60'
										: isOpen
											? 'border-accent'
											: 'border-border'
							]}
						>
							{#if selectedChoice}
								<span class="min-w-0 flex-1 truncate">{stripTags(selectedChoice.text.en)}</span>
							{:else}
								<span class="min-w-0 flex-1 truncate text-text-muted">-- Select an option --</span>
							{/if}
							<svg
								xmlns="http://www.w3.org/2000/svg"
								viewBox="0 0 20 20"
								fill="currentColor"
								aria-hidden="true"
								class={[
									'size-4 shrink-0 text-text-muted transition-transform',
									isOpen ? 'rotate-180' : ''
								]}
							>
								<path
									fill-rule="evenodd"
									d="M5.23 7.21a.75.75 0 0 1 1.06.02L10 11.168l3.71-3.938a.75.75 0 1 1 1.08 1.04l-4.25 4.5a.75.75 0 0 1-1.08 0l-4.25-4.5a.75.75 0 0 1 .02-1.06Z"
									clip-rule="evenodd"
								/>
							</svg>
						</button>

						{#if isOpen}
							<div
								role="listbox"
								aria-label={stripTags(slot.label.en)}
								class="absolute right-0 z-30 mt-1.5 max-h-72 w-max max-w-[min(36rem,calc(100vw-3rem))] min-w-full divide-y divide-border/70 overflow-y-auto rounded-lg border border-border bg-surface shadow-xl ring-1 ring-black/40"
							>
								{#each slot.choices as choice (choice.id)}
									{@const active = selectedId === choice.id}
									<button
										type="button"
										role="option"
										aria-selected={active}
										onclick={() => selectDropdownChoice(slot.id, choice.id)}
										class={[
											'flex w-full cursor-pointer items-start gap-2 px-3.5 py-2.5 text-left text-sm whitespace-normal transition-colors first:rounded-t-lg last:rounded-b-lg',
											active
												? 'bg-accent/15 font-medium text-text'
												: 'text-text hover:bg-surface-hover'
										]}
									>
										<span class="min-w-0 flex-1">
											<RichHtml html={choice.text.en} inline class="block text-sm leading-snug" />
											{#if showVi && choice.text.vi && choice.text.vi !== choice.text.en}
												<RichHtml
													html={choice.text.vi}
													inline
													class="mt-0.5 block text-xs leading-snug text-accent/90"
												/>
											{/if}
										</span>
										{#if active}
											<svg
												xmlns="http://www.w3.org/2000/svg"
												viewBox="0 0 20 20"
												fill="currentColor"
												aria-hidden="true"
												class="mt-0.5 size-4 shrink-0 text-accent"
											>
												<path
													fill-rule="evenodd"
													d="M16.704 4.153a.75.75 0 0 1 .143 1.052l-8 10.5a.75.75 0 0 1-1.127.075l-4.5-4.5a.75.75 0 0 1 1.06-1.06l3.894 3.893 7.48-9.817a.75.75 0 0 1 1.05-.143Z"
													clip-rule="evenodd"
												/>
											</svg>
										{/if}
									</button>
								{/each}
							</div>
						{/if}
					</div>
				{/if}
			</div>
		{/each}
	</div>
</div>
