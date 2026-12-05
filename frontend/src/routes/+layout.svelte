<script lang="ts">
	import './layout.css';
	import favicon from '#lib/assets/favicon.svg';
	import Header from '#lib/components/Header.svelte';
	import type { LayoutProps } from './$types';

	let { children }: LayoutProps = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
	<title>Dump Practice</title>
</svelte:head>

<div class="flex min-h-screen flex-col bg-bg text-text">
	<a
		href="#main-content"
		class="sr-only focus:not-sr-only focus:fixed focus:top-3 focus:left-3 focus:z-50 focus:rounded-lg focus:bg-accent focus:px-4 focus:py-2 focus:text-sm focus:font-semibold focus:text-white focus:ring-2 focus:ring-white focus:outline-none"
	>
		Skip to content
	</a>
	<Header />
	<main
		id="main-content"
		tabindex="-1"
		class="mx-auto w-full max-w-7xl flex-1 px-4 py-8 focus:outline-none sm:px-6"
	>
		{@render children()}
	</main>
</div>
