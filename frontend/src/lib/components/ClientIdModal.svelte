<script lang="ts">
	import { untrack } from 'svelte';
	import { isApiError } from '#lib/api/client';
	import { renameClientId, syncClientId } from '#lib/api/identity';
	import Button from '#lib/components/ui/Button.svelte';
	import Modal from '#lib/components/ui/Modal.svelte';
	import { setClientId } from '#lib/utils/client-id';

	type ModalMode = 'rename' | 'sync';

	interface Props {
		clientId: string;
		onclose: () => void;
		onupdated: (nextClientId: string) => void;
	}

	const CLIENT_ID_PATTERN = /^[a-zA-Z0-9_-]{3,64}$/;
	const MODE_COPY = {
		rename: {
			tab: 'Rename ID',
			label: 'New Client ID',
			placeholder: '',
			submit: 'Save',
			submitting: 'Saving...'
		},
		sync: {
			tab: 'Sync from Device',
			label: 'Existing Client ID',
			placeholder: 'Enter existing Client ID...',
			submit: 'Sync',
			submitting: 'Syncing...'
		}
	} as const;

	let { clientId, onclose, onupdated }: Props = $props();

	let modalMode = $state<ModalMode>('rename');
	let draftClientId = $state('');
	let saving = $state(false);
	let errorMessage = $state<string | null>(null);
	let copied = $state(false);
	let modeCopy = $derived(MODE_COPY[modalMode]);
	let copyTimer: ReturnType<typeof setTimeout> | undefined;

	const close = () => {
		if (!saving) onclose();
	};

	const switchMode = (nextMode: ModalMode) => {
		if (saving || modalMode === nextMode) return;
		modalMode = nextMode;
		draftClientId = nextMode === 'rename' ? clientId : '';
		errorMessage = null;
	};

	const copyClientId = async () => {
		if (!clientId) return;
		try {
			await navigator.clipboard.writeText(clientId);
			copied = true;
			clearTimeout(copyTimer);
			copyTimer = setTimeout(() => {
				copied = false;
			}, 1500);
		} catch {
			// Ignore clipboard permission errors.
		}
	};

	const getErrorMessage = (err: unknown): string => {
		if (isApiError(err)) {
			if (err.status === 409) return 'Client ID already exists. Please choose another one.';
			if (err.status === 404) return 'Client ID not found. Please check the ID and try again.';
			return err.message;
		}
		return err instanceof Error ? err.message : 'Failed to update Client ID.';
	};

	const handleSubmit = async (event: SubmitEvent) => {
		event.preventDefault();
		const trimmed = draftClientId.trim();

		if (!CLIENT_ID_PATTERN.test(trimmed)) {
			errorMessage = "Client ID must be 3–64 characters using letters, numbers, '-' or '_'.";
			return;
		}

		if (trimmed === clientId) {
			onclose();
			return;
		}

		saving = true;
		errorMessage = null;
		try {
			const res =
				modalMode === 'rename' ? await renameClientId(trimmed) : await syncClientId(trimmed);
			setClientId(res.clientId);
			onupdated(res.clientId);
			window.location.reload();
		} catch (err) {
			errorMessage = getErrorMessage(err);
		} finally {
			saving = false;
		}
	};

	$effect(() => {
		untrack(() => {
			draftClientId = clientId;
		});
		return () => clearTimeout(copyTimer);
	});
</script>

<Modal labelledBy="client-id-dialog-title" onclose={close} paddingClass="p-5">
	<div class="flex items-center justify-between">
		<h2 id="client-id-dialog-title" class="text-base font-semibold text-text">Client ID</h2>
		<button
			type="button"
			onclick={close}
			aria-label="Close"
			class="cursor-pointer rounded-md px-2 py-1 text-xs text-text-muted hover:bg-surface-hover hover:text-text"
		>
			✕
		</button>
	</div>

	<div
		role="tablist"
		aria-label="Client ID actions"
		class="mt-3 grid grid-cols-2 gap-1 rounded-lg border border-border bg-bg p-1"
	>
		{#each ['rename', 'sync'] as const as mode (mode)}
			<button
				type="button"
				role="tab"
				aria-selected={modalMode === mode}
				onclick={() => switchMode(mode)}
				disabled={saving}
				class={[
					'cursor-pointer rounded-md px-3 py-1.5 text-xs font-semibold transition-colors',
					modalMode === mode ? 'bg-surface-hover text-text' : 'text-text-muted hover:text-text'
				]}
			>
				{MODE_COPY[mode].tab}
			</button>
		{/each}
	</div>

	{#if modalMode === 'rename'}
		<p class="mt-3 text-xs leading-relaxed text-text-muted">
			Rename your current ID while keeping your progress. Must not exist yet (3–64 chars: letters,
			numbers, <code class="text-text">-</code>, <code class="text-text">_</code>).
		</p>
	{:else}
		<p
			class="mt-3 rounded-lg border border-amber-500/30 bg-amber-500/10 px-3 py-2 text-xs leading-relaxed text-amber-200"
		>
			Enter an existing Client ID from another device. Unanswered questions, flags, notes, and votes
			from this browser will be merged into that ID (the target ID's existing answers take priority
			on conflicts).
		</p>
	{/if}

	<form onsubmit={handleSubmit} class="mt-4 space-y-3">
		<div>
			<div class="mb-1 flex items-center justify-between">
				<label for="client-id-input" class="text-xs font-medium text-text-muted">
					{modeCopy.label}
				</label>
				<button
					type="button"
					onclick={copyClientId}
					class="cursor-pointer text-xs font-medium text-accent hover:underline"
				>
					{copied ? 'Copied!' : 'Copy current'}
				</button>
			</div>
			<input
				id="client-id-input"
				type="text"
				bind:value={draftClientId}
				placeholder={modeCopy.placeholder}
				disabled={saving}
				autocomplete="off"
				spellcheck="false"
				class="w-full rounded-lg border border-border bg-bg px-3 py-2 font-mono text-sm text-text placeholder:text-text-muted/50 focus:border-accent focus:outline-none"
			/>
		</div>

		{#if errorMessage}
			<p
				role="alert"
				class="rounded-lg border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-300"
			>
				{errorMessage}
			</p>
		{/if}

		<div class="flex items-center justify-end gap-2 pt-1">
			<Button variant="secondary" size="sm" onclick={close} disabled={saving}>Cancel</Button>
			<Button type="submit" variant="primary" size="sm" disabled={saving}>
				{saving ? modeCopy.submitting : modeCopy.submit}
			</Button>
		</div>
	</form>
</Modal>
