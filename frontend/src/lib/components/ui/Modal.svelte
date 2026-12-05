<script lang="ts">
	import type { Snippet } from 'svelte';
	import { createOverlayGuard, getFocusableElements, trapTabKey } from '#lib/utils/focus-trap';

	interface Props {
		labelledBy: string;
		onclose: () => void;
		maxWidth?: string;
		paddingClass?: string;
		class?: string;
		children: Snippet;
	}

	let {
		labelledBy,
		onclose,
		maxWidth = 'max-w-md',
		paddingClass = 'p-6',
		class: className = '',
		children
	}: Props = $props();

	let dialogEl: HTMLDivElement | null = null;
	let overlayGuard: ReturnType<typeof createOverlayGuard> | null = null;
	let pointerDownOnBackdrop = false;

	const attachDialog = (el: HTMLDivElement) => {
		const guard = createOverlayGuard();
		dialogEl = el;
		overlayGuard = guard;
		const prevFocused =
			document.activeElement instanceof HTMLElement ? document.activeElement : null;
		const prevOverflow = document.body.style.overflow;
		document.body.style.overflow = 'hidden';

		const focusable = getFocusableElements(el);
		(focusable[0] ?? el).focus();

		return () => {
			if (dialogEl === el) dialogEl = null;
			guard.release();
			if (overlayGuard === guard) overlayGuard = null;
			document.body.style.overflow = prevOverflow;
			prevFocused?.focus();
		};
	};

	const handleWindowKeydown = (e: KeyboardEvent) => {
		if (!overlayGuard?.isTop()) return;
		if (e.key === 'Escape') {
			e.preventDefault();
			onclose();
			return;
		}
		trapTabKey(e, dialogEl);
	};
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div
	role="presentation"
	onpointerdown={(e) => {
		pointerDownOnBackdrop = e.target === e.currentTarget;
	}}
	onclick={(e) => {
		if (pointerDownOnBackdrop && e.target === e.currentTarget) onclose();
		pointerDownOnBackdrop = false;
	}}
	class="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4"
>
	<div
		{@attach attachDialog}
		role="dialog"
		aria-modal="true"
		aria-labelledby={labelledBy}
		tabindex="-1"
		class={[
			'w-full rounded-xl border border-border bg-surface shadow-2xl focus:outline-none',
			paddingClass,
			maxWidth,
			className
		]}
	>
		{@render children()}
	</div>
</div>
