<script lang="ts">
	import type { Snippet } from 'svelte';

	type ButtonVariant = 'primary' | 'secondary' | 'surface' | 'accent' | 'danger' | 'warning';
	type ButtonSize = 'xs' | 'sm' | 'md';

	interface Props {
		variant?: ButtonVariant;
		size?: ButtonSize;
		href?: string;
		type?: 'button' | 'submit' | 'reset';
		disabled?: boolean;
		title?: string;
		ariaLabel?: string;
		ariaPressed?: boolean;
		class?: string;
		onclick?: (e: MouseEvent) => void;
		children: Snippet;
	}

	const VARIANT_CLASSES: Readonly<Record<ButtonVariant, string>> = {
		primary: 'border-transparent bg-accent font-semibold text-white hover:bg-accent-hover',
		secondary: 'border-border bg-bg text-text hover:bg-surface-hover',
		surface: 'border-border bg-surface text-text-muted hover:bg-surface-hover hover:text-text',
		accent: 'border-accent/40 bg-accent/15 text-accent hover:bg-accent/25',
		danger: 'border-red-500/40 bg-red-500/10 text-red-300 hover:bg-red-500/20',
		warning: 'border-amber-500/40 bg-amber-500/15 text-amber-300 hover:bg-amber-500/25'
	};

	const SIZE_CLASSES: Readonly<Record<ButtonSize, string>> = {
		xs: 'rounded-md px-2.5 py-0.5 text-xs',
		sm: 'rounded-md px-2.5 py-1 text-xs',
		md: 'rounded-lg px-3.5 py-2 text-xs'
	};

	const BASE_CLASS =
		'inline-flex cursor-pointer items-center justify-center gap-1.5 border font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent/60 focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-40';

	let {
		variant = 'secondary',
		size = 'md',
		href,
		type = 'button',
		disabled = false,
		title,
		ariaLabel,
		ariaPressed,
		class: className = '',
		onclick,
		children
	}: Props = $props();

	let classes = $derived([
		BASE_CLASS,
		VARIANT_CLASSES[variant],
		SIZE_CLASSES[size],
		href && disabled ? 'pointer-events-none cursor-not-allowed opacity-40' : '',
		className
	]);
</script>

{#if href}
	<!-- eslint-disable svelte/no-navigation-without-resolve -->
	<a
		href={disabled ? undefined : href}
		aria-disabled={disabled || undefined}
		tabindex={disabled ? -1 : undefined}
		{title}
		aria-label={ariaLabel}
		onclick={(e) => {
			if (disabled) {
				e.preventDefault();
				return;
			}
			onclick?.(e);
		}}
		class={classes}
	>
		{@render children()}
	</a>
	<!-- eslint-enable svelte/no-navigation-without-resolve -->
{:else}
	<button
		{type}
		{disabled}
		{title}
		aria-label={ariaLabel}
		aria-pressed={ariaPressed}
		{onclick}
		class={classes}
	>
		{@render children()}
	</button>
{/if}
