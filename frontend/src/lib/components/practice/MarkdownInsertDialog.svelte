<script lang="ts">
	import Button from '#lib/components/ui/Button.svelte';
	import { createOverlayGuard } from '#lib/utils/focus-trap';

	interface Props {
		kind: 'link' | 'image';
		linkText: string;
		url: string;
		error: string | null;
		onsubmit: () => void;
		oncancel: () => void;
	}

	let {
		kind,
		linkText = $bindable(''),
		url = $bindable(''),
		error,
		onsubmit,
		oncancel
	}: Props = $props();

	let overlayGuard: ReturnType<typeof createOverlayGuard> | null = null;

	const attachFocus = (el: HTMLInputElement) => {
		void kind;
		const guard = createOverlayGuard();
		overlayGuard = guard;
		el.focus();
		return () => {
			guard.release();
			if (overlayGuard === guard) overlayGuard = null;
		};
	};
</script>

<svelte:window
	onkeydown={(e: KeyboardEvent) => {
		if (overlayGuard?.isTop() && e.key === 'Escape') {
			e.preventDefault();
			oncancel();
		}
	}}
/>

<form
	onsubmit={(e) => {
		e.preventDefault();
		onsubmit();
	}}
	class="space-y-2 border-b border-border bg-surface/60 px-3 py-2.5"
>
	{#if kind === 'link'}
		<div class="grid gap-2 sm:grid-cols-2">
			<input
				{@attach attachFocus}
				type="text"
				bind:value={linkText}
				placeholder="Link text"
				aria-label="Link text"
				class="w-full rounded border border-border bg-bg px-2.5 py-1 text-xs text-text placeholder:text-text-muted/70 focus:border-accent focus:outline-none"
			/>
			<input
				type="url"
				bind:value={url}
				placeholder="https://example.com"
				aria-label="Link URL"
				class="w-full rounded border border-border bg-bg px-2.5 py-1 text-xs text-text placeholder:text-text-muted/70 focus:border-accent focus:outline-none"
			/>
		</div>
	{:else}
		<div class="space-y-1.5">
			<input
				{@attach attachFocus}
				type="url"
				bind:value={url}
				placeholder="https://... (or Google Drive share link)"
				aria-label="Image URL"
				class="w-full rounded border border-border bg-bg px-2.5 py-1 text-xs text-text placeholder:text-text-muted/70 focus:border-accent focus:outline-none"
			/>
			<p class="text-[11px] text-text-muted">
				Supports direct image URLs and public Google Drive links (Anyone with the link).
			</p>
		</div>
	{/if}

	{#if error}
		<p role="alert" class="text-[11px] text-red-400">{error}</p>
	{/if}

	<div class="flex items-center justify-end gap-1.5">
		<Button variant="secondary" size="xs" onclick={oncancel}>Cancel</Button>
		<Button type="submit" variant="primary" size="xs">
			{kind === 'link' ? 'Insert link' : 'Insert image'}
		</Button>
	</div>
</form>
