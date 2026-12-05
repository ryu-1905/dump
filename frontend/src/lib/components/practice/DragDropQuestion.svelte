<script lang="ts">
	import DragDropTargetSlot from '#lib/components/practice/DragDropTargetSlot.svelte';
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import {
		placePoolItemInTarget,
		removeTargetValue,
		swapSequenceTargets
	} from '#lib/utils/drag-drop';
	import type { DragDropItem, DragDropSpec } from '#lib/types/exam';

	interface Props {
		spec: DragDropSpec;
		answerKey: Readonly<Record<string, string>> | null;
		value: Readonly<Record<string, string>>;
		revealed: boolean;
		disabled: boolean;
		showVi: boolean;
		onchange: (next: Record<string, string>) => void;
	}

	let { spec, answerKey, value, revealed, disabled, showVi, onchange }: Props = $props();

	let activePoolId = $state<string | null>(null);
	let draggedPoolId = $state<string | null>(null);
	let dragOverTargetId = $state<string | null>(null);

	let poolMap = $derived(new Map<string, DragDropItem>(spec.pool.map((item) => [item.id, item])));
	let usedPoolIds = $derived(new Set(Object.values(value)));

	const handlePlace = (targetId: string, poolId: string) => {
		if (disabled || !poolMap.has(poolId)) return;
		onchange(placePoolItemInTarget(value, targetId, poolId, spec.reusable));
		activePoolId = null;
		draggedPoolId = null;
	};
</script>

<div class="space-y-3">
	<p class="text-xs text-text-muted">
		{spec.mode === 'sequence'
			? 'Place items into the ordered steps (drag & drop, or click an item then click a slot).'
			: 'Match items from the pool to the targets (drag & drop, or click an item then click a target).'}
	</p>

	<div class="grid gap-4 lg:grid-cols-2">
		<div class="space-y-2">
			<h3 class="text-xs font-semibold tracking-wide text-text-muted uppercase">
				Answer Pool {spec.reusable ? '(Reusable)' : ''}
			</h3>
			<div class="space-y-2">
				{#each spec.pool as item (item.id)}
					{@const isUsed = !spec.reusable && usedPoolIds.has(item.id)}
					{@const isSelected = activePoolId === item.id}
					<button
						type="button"
						{disabled}
						aria-pressed={isSelected}
						draggable={!disabled}
						ondragstart={(e) => {
							draggedPoolId = item.id;
							e.dataTransfer?.setData('text/plain', item.id);
						}}
						ondragend={() => {
							draggedPoolId = null;
							dragOverTargetId = null;
						}}
						onclick={() => (activePoolId = activePoolId === item.id ? null : item.id)}
						class={[
							'w-full cursor-pointer rounded-lg border px-3 py-2.5 text-left text-xs transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none',
							isSelected
								? 'border-accent bg-accent/15 text-text'
								: isUsed
									? 'border-border/50 bg-bg/50 text-text-muted opacity-55'
									: 'border-border bg-bg text-text hover:border-accent/50 hover:bg-surface-hover'
						]}
					>
						<RichHtml html={item.text.en} inline />
						{#if showVi && item.text.vi && item.text.vi !== item.text.en}
							<RichHtml html={item.text.vi} inline class="mt-1 block text-accent/90" />
						{/if}
					</button>
				{/each}
			</div>
		</div>

		<div class="space-y-2">
			<h3 class="text-xs font-semibold tracking-wide text-text-muted uppercase">
				{spec.mode === 'sequence' ? 'Ordered Sequence' : 'Targets'}
			</h3>
			<div class="space-y-2">
				{#each spec.targets as target, i (target.id)}
					{@const placedId = value[target.id]}
					{@const expectedId = answerKey?.[target.id]}
					{@const isCorrect = revealed && Boolean(expectedId) && placedId === expectedId}
					{@const isWrong = revealed && Boolean(expectedId) && placedId !== expectedId}
					<DragDropTargetSlot
						{target}
						index={i}
						totalTargets={spec.targets.length}
						isSequence={spec.mode === 'sequence'}
						placedItem={placedId ? (poolMap.get(placedId) ?? null) : null}
						expectedItem={expectedId ? (poolMap.get(expectedId) ?? null) : null}
						{isCorrect}
						{isWrong}
						hasActivePool={activePoolId !== null}
						isDragOver={dragOverTargetId === target.id}
						{disabled}
						{showVi}
						onplace={() => {
							if (activePoolId) handlePlace(target.id, activePoolId);
						}}
						onclear={() => {
							if (!disabled) onchange(removeTargetValue(value, target.id));
						}}
						onmove={(delta: -1 | 1) => {
							if (disabled) return;
							const next = swapSequenceTargets(value, spec.targets, i, delta);
							if (next) onchange(next);
						}}
						ondragoverchange={(over: boolean) => (dragOverTargetId = over ? target.id : null)}
						ondropitem={(raw: string) => {
							const id = draggedPoolId ?? raw;
							if (id && poolMap.has(id)) handlePlace(target.id, id);
						}}
					/>
				{/each}
			</div>
		</div>
	</div>
</div>
