<script lang="ts">
	interface Props {
		value: number;
		label?: string;
		barClass?: string;
		trackClass?: string;
		heightClass?: string;
		class?: string;
	}

	let {
		value,
		label = 'Progress',
		barClass = 'bg-accent',
		trackClass = 'bg-bg',
		heightClass = 'h-1.5',
		class: className = ''
	}: Props = $props();

	let clamped = $derived(Math.min(100, Math.max(0, Math.round(value))));
</script>

<div
	role="progressbar"
	aria-label={label}
	aria-valuenow={clamped}
	aria-valuemin={0}
	aria-valuemax={100}
	class={['w-full overflow-hidden rounded-full', trackClass, heightClass, className]}
>
	<div class={['h-full rounded-full transition-all', barClass]} style:width="{clamped}%"></div>
</div>
