<script lang="ts">
	interface Props {
		checked: boolean;
		label: string;
		ariaLabel: string;
		title?: string;
		ontoggle: () => void;
		class?: string;
	}

	let { checked, label, ariaLabel, title, ontoggle, class: className = '' }: Props = $props();
</script>

<button
	type="button"
	role="switch"
	aria-checked={checked}
	aria-label={ariaLabel}
	{title}
	onclick={ontoggle}
	class={[
		'inline-flex cursor-pointer items-center gap-2 rounded-lg border px-2.5 py-1 text-xs font-semibold transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none',
		checked
			? 'border-accent/50 bg-accent/15 text-accent hover:bg-accent/25'
			: 'border-border bg-bg text-text-muted hover:border-accent/40 hover:bg-surface-hover hover:text-text',
		className
	]}
>
	<span>{label}</span>
	<span
		aria-hidden="true"
		class={[
			'relative inline-flex h-3.5 w-6 items-center rounded-full transition-colors',
			checked ? 'bg-accent' : 'bg-border'
		]}
	>
		<span
			class={[
				'inline-block h-2.5 w-2.5 rounded-full bg-white transition-transform',
				checked ? 'translate-x-3' : 'translate-x-0.5'
			]}
		></span>
	</span>
</button>
