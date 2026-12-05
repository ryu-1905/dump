<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		title: string;
		message: string;
		compact?: boolean;
		children?: Snippet;
	}

	let { title, message, compact = false, children }: Props = $props();
</script>

<div
	role="alert"
	class={[
		'rounded-xl border border-red-500/30 bg-red-500/10 text-sm text-red-300',
		compact ? 'p-5' : 'p-6'
	]}
>
	<p class="font-medium">{title}</p>
	<p class="mt-1 text-xs text-red-300/80">{message}</p>
	{#if children}
		<div class="mt-4 flex flex-wrap items-center gap-2.5">
			{@render children()}
		</div>
	{/if}
</div>
