<script lang="ts">
	import { marked, type MarkedToken, type Token, type Tokens } from 'marked';
	import { decodeEntities, resolveImageUrl, safeHttpUrl } from '#lib/utils/markdown-url';

	interface Props {
		content: string;
		compact?: boolean;
	}

	let { content, compact = false }: Props = $props();

	let tokens = $derived<Token[]>(marked.lexer(content, { gfm: true, breaks: true }));
	let brokenImages = $state<Readonly<Record<string, boolean>>>({});

	const subTokens = (token: Token): readonly Token[] =>
		'tokens' in token && Array.isArray(token.tokens) ? token.tokens : [];

	const tokenText = (token: Token): string =>
		'text' in token && typeof token.text === 'string' ? token.text : token.raw;

	const asMarked = (token: Token): MarkedToken => token as MarkedToken;
</script>

{#snippet renderImage(url: string, alt: string)}
	{#if brokenImages[url]}
		<span
			class="my-1 inline-block rounded border border-border bg-bg px-2 py-1 text-xs text-text-muted"
		>
			[Image unavailable: {alt || url}]
		</span>
	{:else}
		<img
			src={url}
			alt={alt || 'Note image'}
			loading="lazy"
			referrerpolicy="no-referrer"
			onerror={() => (brokenImages = { ...brokenImages, [url]: true })}
			class="my-1.5 max-h-72 max-w-full rounded-lg border border-border bg-bg object-contain"
		/>
	{/if}
{/snippet}

{#snippet renderInline(inlineTokens: readonly Token[])}
	{#each inlineTokens as rawToken, i (`${rawToken.type}-${rawToken.raw.length}-${i}`)}
		{@const token = asMarked(rawToken)}
		{#if token.type === 'text'}
			{@const sub = subTokens(token)}
			{#if sub.length > 0}
				{@render renderInline(sub)}
			{:else}
				{decodeEntities(token.text)}
			{/if}
		{:else if token.type === 'strong'}
			<strong class="font-semibold text-text">
				{@render renderInline(token.tokens)}
			</strong>
		{:else if token.type === 'em'}
			<em class="italic">
				{@render renderInline(token.tokens)}
			</em>
		{:else if token.type === 'del'}
			<del class="line-through opacity-75">
				{@render renderInline(token.tokens)}
			</del>
		{:else if token.type === 'codespan'}
			<code
				class="rounded border border-border bg-bg px-1 py-0.5 font-mono text-[0.85em] text-text"
			>
				{decodeEntities(token.text)}
			</code>
		{:else if token.type === 'br'}
			<br />
		{:else if token.type === 'escape'}
			{decodeEntities(token.text)}
		{:else if token.type === 'link'}
			{@const url = safeHttpUrl(token.href)}
			{#if url}
				<!-- eslint-disable svelte/no-navigation-without-resolve -->
				<a
					href={url}
					target="_blank"
					rel="noopener noreferrer"
					class="break-words text-accent underline underline-offset-2 hover:text-accent-light"
				>
					{#if token.tokens.length > 0}
						{@render renderInline(token.tokens)}
					{:else}
						{decodeEntities(token.text)}
					{/if}
				</a>
				<!-- eslint-enable svelte/no-navigation-without-resolve -->
			{:else}
				{decodeEntities(token.text)}
			{/if}
		{:else if token.type === 'image'}
			{@const url = resolveImageUrl(token.href)}
			{#if url}
				{@render renderImage(url, decodeEntities(token.text))}
			{:else}
				{token.raw}
			{/if}
		{:else if token.type === 'checkbox'}
			<!-- rendered by renderListItem -->
		{:else}
			{token.raw}
		{/if}
	{/each}
{/snippet}

{#snippet renderListItem(item: Tokens.ListItem)}
	<li class="leading-relaxed">
		{#if item.task}
			<span class="inline-flex items-start gap-1.5">
				<input
					type="checkbox"
					checked={Boolean(item.checked)}
					disabled
					aria-label={item.checked ? 'Completed task' : 'Incomplete task'}
					class="mt-1 accent-accent"
				/>
				<span class="min-w-0 flex-1 space-y-1">
					{@render renderBlocks(item.tokens)}
				</span>
			</span>
		{:else}
			{@render renderBlocks(item.tokens)}
		{/if}
	</li>
{/snippet}

{#snippet renderBlocks(blockTokens: readonly Token[])}
	{#each blockTokens as rawToken, i (`${rawToken.type}-${rawToken.raw.length}-${i}`)}
		{@const token = asMarked(rawToken)}
		{#if token.type === 'space' || token.type === 'def' || token.type === 'checkbox'}
			<!-- spacing / link definitions / task checkbox rendered by renderListItem -->
		{:else if token.type === 'heading'}
			{#if token.depth === 1}
				<h3 class={[compact ? 'text-sm' : 'text-base', 'font-bold text-text']}>
					{@render renderInline(token.tokens)}
				</h3>
			{:else if token.depth === 2}
				<h4 class={[compact ? 'text-xs' : 'text-sm', 'font-bold text-text']}>
					{@render renderInline(token.tokens)}
				</h4>
			{:else}
				<h5 class={[compact ? 'text-xs' : 'text-sm', 'font-semibold text-text']}>
					{@render renderInline(token.tokens)}
				</h5>
			{/if}
		{:else if token.type === 'paragraph'}
			<p class="leading-relaxed">
				{@render renderInline(token.tokens)}
			</p>
		{:else if token.type === 'text'}
			{@const sub = subTokens(token)}
			{#if sub.length > 0}
				<span>{@render renderInline(sub)}</span>
			{:else}
				<span>{decodeEntities(token.text)}</span>
			{/if}
		{:else if token.type === 'blockquote'}
			<blockquote class="space-y-1.5 border-l-2 border-accent/70 pl-3 text-text-muted">
				{@render renderBlocks(token.tokens)}
			</blockquote>
		{:else if token.type === 'list'}
			{#if token.ordered}
				<ol
					start={typeof token.start === 'number' ? token.start : 1}
					class="list-decimal space-y-1 pl-5"
				>
					{#each token.items as item, idx (`${item.raw.length}-${idx}`)}
						{@render renderListItem(item)}
					{/each}
				</ol>
			{:else}
				<ul class="list-disc space-y-1 pl-5">
					{#each token.items as item, idx (`${item.raw.length}-${idx}`)}
						{@render renderListItem(item)}
					{/each}
				</ul>
			{/if}
		{:else if token.type === 'table'}
			<div class="overflow-x-auto">
				<table class="w-full border-collapse text-left text-xs">
					<thead>
						<tr>
							{#each token.header as cell, ci (`h-${ci}`)}
								<th
									class="border border-border bg-surface-hover px-2.5 py-1.5 font-semibold text-text"
								>
									{@render renderInline(cell.tokens)}
								</th>
							{/each}
						</tr>
					</thead>
					<tbody>
						{#each token.rows as row, ri (`r-${ri}`)}
							<tr>
								{#each row as cell, ci (`c-${ri}-${ci}`)}
									<td class="border border-border px-2.5 py-1.5 align-top">
										{@render renderInline(cell.tokens)}
									</td>
								{/each}
							</tr>
						{/each}
					</tbody>
				</table>
			</div>
		{:else if token.type === 'code'}
			<pre
				class="overflow-x-auto rounded-md border border-border bg-bg p-2.5 font-mono text-xs text-text"><code
					>{tokenText(token)}</code
				></pre>
		{:else if token.type === 'hr'}
			<hr class="border-border" />
		{:else}
			<p class="whitespace-pre-line">{rawToken.raw}</p>
		{/if}
	{/each}
{/snippet}

<div class={[compact ? 'text-xs' : 'text-sm', 'space-y-2 break-words text-text']}>
	{@render renderBlocks(tokens)}
</div>
