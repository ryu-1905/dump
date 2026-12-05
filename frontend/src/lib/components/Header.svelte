<script lang="ts">
	import { untrack } from 'svelte';
	import { resolve } from '$app/paths';
	import { page } from '$app/state';
	import { ensureClientIdReady, isApiError } from '#lib/api/client';
	import { ensureClient, registerClient } from '#lib/api/identity';
	import ClientIdModal from '#lib/components/ClientIdModal.svelte';
	import ToggleSwitch from '#lib/components/ui/ToggleSwitch.svelte';
	import { headerState } from '#lib/state/header.svelte';
	import { CLIENT_ID_KEY, readStoredClientId, setClientId } from '#lib/utils/client-id';

	const SHOW_VI_KEY = 'dump_show_vi';
	const INTERACTIVE_CLASS =
		'inline-flex min-h-11 items-center rounded-lg transition-all focus-visible:ring-2 focus-visible:ring-accent focus-visible:ring-offset-2 focus-visible:ring-offset-surface focus-visible:outline-none active:translate-y-px motion-reduce:transition-none motion-reduce:active:translate-y-0 sm:min-h-9';

	let isExamRoute = $derived(Boolean(page.route.id?.startsWith('/exams/[id]') && page.params.id));
	let centerLabel = $derived(
		isExamRoute ? (headerState.examCode ?? page.params.id?.toUpperCase() ?? 'Home') : 'Home'
	);
	let centerHref = $derived(
		isExamRoute && page.params.id ? resolve('/exams/[id]', { id: page.params.id }) : resolve('/')
	);
	let active = $derived(page.route.id === '/' || isExamRoute);

	let clientId = $state('');
	let modalOpen = $state(false);

	const toggleVi = () => {
		headerState.showVi = !headerState.showVi;
		try {
			window.localStorage.setItem(SHOW_VI_KEY, String(headerState.showVi));
		} catch {
			// Ignore storage errors.
		}
	};

	const initClientId = async (isCancelled: () => boolean) => {
		const existing = readStoredClientId();
		if (existing) {
			clientId = existing;
			try {
				await ensureClient(existing);
				return;
			} catch (err) {
				if (isCancelled() || !(isApiError(err) && err.status === 404)) return;
			}
			try {
				const res = await registerClient(existing);
				if (!isCancelled() && res.clientId) {
					setClientId(res.clientId);
					clientId = res.clientId;
				}
			} catch {
				// Ignore background registration errors.
			}
			return;
		}

		const ready = await ensureClientIdReady();
		if (!isCancelled()) clientId = ready;
	};

	$effect(() => {
		let cancelled = false;
		untrack(() => {
			try {
				headerState.showVi = window.localStorage.getItem(SHOW_VI_KEY) === 'true';
			} catch {
				headerState.showVi = false;
			}
			void initClientId(() => cancelled);
		});
		return () => {
			cancelled = true;
		};
	});
</script>

<svelte:window
	onstorage={(e: StorageEvent) => {
		if (e.key === SHOW_VI_KEY) {
			headerState.showVi = e.newValue === 'true';
		} else if (e.key === CLIENT_ID_KEY) {
			clientId = e.newValue?.trim() ?? '';
		}
	}}
/>

<header class="sticky top-0 z-40 border-b border-border bg-surface/85 backdrop-blur-md">
	<div
		class="mx-auto grid h-16 w-full max-w-7xl grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-2 px-4 sm:grid-cols-[1fr_auto_1fr] sm:px-6"
	>
		<a
			href={resolve('/')}
			aria-label="Home"
			class={[
				INTERACTIVE_CLASS,
				'min-w-11 justify-center justify-self-start hover:opacity-90 sm:min-w-9'
			]}
		>
			<span
				class="flex h-8 w-8 items-center justify-center rounded-lg bg-accent/15 text-sm font-bold text-accent ring-1 ring-accent/30"
			>
				D
			</span>
		</a>

		<nav aria-label="Main navigation" class="min-w-0 justify-self-start sm:justify-self-center">
			<a
				href={centerHref}
				aria-current={page.url.pathname === centerHref ? 'page' : undefined}
				class={[
					INTERACTIVE_CLASS,
					'max-w-full px-3 py-1.5 text-sm font-medium',
					isExamRoute ? 'font-mono tracking-wide' : '',
					active
						? 'bg-surface-hover text-text'
						: 'text-text-muted hover:bg-surface-hover/60 hover:text-text'
				]}
			>
				<span class="truncate">{centerLabel}</span>
			</a>
		</nav>

		<div class="flex items-center gap-2 justify-self-end">
			{#if isExamRoute}
				<ToggleSwitch
					checked={headerState.showVi}
					label="VN"
					ariaLabel="Toggle Vietnamese translation"
					title={headerState.showVi
						? 'Nhấn để bật/tắt dịch tiếng Việt'
						: 'Toggle Vietnamese translation'}
					ontoggle={toggleVi}
					class="min-h-11 sm:min-h-9"
				/>
			{/if}

			{#if clientId}
				<button
					type="button"
					onclick={() => (modalOpen = true)}
					aria-label={`Client ID: ${clientId}. Edit or sync across devices`}
					title={`Client ID: ${clientId} — Rename or sync across devices`}
					class={[
						INTERACTIVE_CLASS,
						'max-w-28 cursor-pointer gap-1.5 border border-border bg-bg px-2.5 py-1 font-mono text-xs text-text-muted hover:border-accent/50 hover:bg-surface-hover hover:text-text sm:max-w-48'
					]}
				>
					<svg
						aria-hidden="true"
						viewBox="0 0 16 16"
						fill="currentColor"
						class="h-3.5 w-3.5 shrink-0 opacity-75"
					>
						<path
							d="M8 8a3 3 0 1 0 0-6 3 3 0 0 0 0 6Zm-5 6a5 5 0 0 1 10 0 .75.75 0 0 1-.75.75H3.75A.75.75 0 0 1 3 14Z"
						/>
					</svg>
					<span class="truncate">{clientId}</span>
					<svg
						aria-hidden="true"
						viewBox="0 0 16 16"
						fill="currentColor"
						class="h-3 w-3 shrink-0 opacity-70"
					>
						<path
							d="M11.013 1.427a1.75 1.75 0 0 1 2.474 0l1.086 1.086a1.75 1.75 0 0 1 0 2.474l-8.61 8.61c-.21.21-.47.364-.756.445l-3.251.93a.75.75 0 0 1-.927-.928l.929-3.25c.081-.286.235-.547.445-.758l8.61-8.61Zm1.414 1.06a.25.25 0 0 0-.354 0L10.811 3.75l1.439 1.44 1.263-1.263a.25.25 0 0 0 0-.354l-1.086-1.086ZM11.189 6.25 9.75 4.81l-6.286 6.287a.25.25 0 0 0-.064.108l-.558 1.953 1.953-.558a.25.25 0 0 0 .108-.064l6.286-6.286Z"
						/>
					</svg>
				</button>
			{/if}
		</div>
	</div>
</header>

{#if modalOpen}
	<ClientIdModal
		{clientId}
		onclose={() => (modalOpen = false)}
		onupdated={(nextId: string) => {
			clientId = nextId;
			modalOpen = false;
		}}
	/>
{/if}
