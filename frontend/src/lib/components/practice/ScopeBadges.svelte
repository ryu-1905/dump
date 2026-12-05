<script lang="ts">
	import type { ScopeBadgeItem } from '#lib/types/exam';

	interface Props {
		badges: readonly ScopeBadgeItem[];
	}

	let { badges }: Props = $props();
</script>

{#if badges.length > 0}
	<div class="flex flex-wrap items-center gap-2">
		{#each badges as badge (badge.label)}
			<span
				class={[
					'inline-flex rounded-full border px-3 py-1 text-xs font-medium',
					badge.muted
						? 'border-border bg-surface text-text-muted'
						: 'border-accent/30 bg-accent/15 text-accent'
				]}
			>
				{badge.label}
			</span>
		{/each}
	</div>
{/if}
