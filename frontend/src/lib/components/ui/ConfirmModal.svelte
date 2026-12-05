<script lang="ts">
	import Button from '#lib/components/ui/Button.svelte';
	import Modal from '#lib/components/ui/Modal.svelte';

	interface Props {
		title: string;
		message: string;
		confirmLabel?: string;
		cancelLabel?: string;
		variant?: 'danger' | 'warning' | 'primary';
		busy?: boolean;
		error?: string | null;
		onconfirm: () => void;
		oncancel: () => void;
	}

	let {
		title,
		message,
		confirmLabel = 'Confirm',
		cancelLabel = 'Cancel',
		variant = 'danger',
		busy = false,
		error = null,
		onconfirm,
		oncancel
	}: Props = $props();

	const titleId = $props.id();
</script>

<Modal
	labelledBy={titleId}
	onclose={() => {
		if (!busy) oncancel();
	}}
>
	<h2 id={titleId} class="text-base font-semibold text-text">{title}</h2>
	<p class="mt-2 text-xs leading-relaxed text-text-muted">{message}</p>

	{#if error}
		<p
			role="alert"
			class="mt-3 rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-300"
		>
			{error}
		</p>
	{/if}

	<div class="mt-5 flex items-center justify-end gap-2">
		<Button variant="secondary" disabled={busy} onclick={oncancel}>{cancelLabel}</Button>
		<Button {variant} disabled={busy} onclick={onconfirm}>
			{busy ? 'Working...' : confirmLabel}
		</Button>
	</div>
</Modal>
