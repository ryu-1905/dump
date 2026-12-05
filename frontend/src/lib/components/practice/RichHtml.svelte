<script lang="ts">
	import { PUBLIC_API_BASE_URL } from '$app/env/public';
	import { sanitizeExamHtml } from '#lib/utils/sanitize-html';

	/**
	 * Renders sanitized exam HTML (Question, Answer, Explanation, Case Study).
	 * NEVER use this component for user-submitted content such as Community Notes.
	 */
	interface Props {
		html: string;
		inline?: boolean;
		class?: string;
	}

	const BLOCK_HTML_RE = /<(p|div|table|ul|ol|li|h[1-6]|pre|blockquote|hr|figure)\b/i;

	let { html, inline = false, class: className = '' }: Props = $props();

	let resolvedHtml = $derived(sanitizeExamHtml(html, PUBLIC_API_BASE_URL));
	let hasBlockHtml = $derived(BLOCK_HTML_RE.test(resolvedHtml));
</script>

{#if inline && !hasBlockHtml}
	<span class={['rich-html rich-html-inline whitespace-pre-line', className]}>
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		{@html resolvedHtml}
	</span>
{:else}
	<div
		class={[
			'rich-html',
			inline ? 'rich-html-inline' : '',
			hasBlockHtml ? 'whitespace-normal' : 'whitespace-pre-line',
			className
		]}
	>
		<!-- eslint-disable-next-line svelte/no-at-html-tags -->
		{@html resolvedHtml}
	</div>
{/if}
