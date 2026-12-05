<script lang="ts">
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import type { CaseStudy } from '#lib/types/exam';

	interface Props {
		caseStudy: CaseStudy;
		showVi: boolean;
	}

	let { caseStudy, showVi }: Props = $props();

	let selectedSectionId = $state<string | null>(null);
	let collapsed = $state(false);

	$effect(() => {
		void caseStudy.id;
		collapsed = false;
		selectedSectionId = null;
	});

	let activeSectionId = $derived(
		caseStudy.sections.some((s) => s.id === selectedSectionId)
			? selectedSectionId
			: (caseStudy.sections[0]?.id ?? null)
	);

	let activeSection = $derived(
		caseStudy.sections.find((s) => s.id === activeSectionId) ?? caseStudy.sections[0] ?? null
	);
</script>

<aside class="flex h-fit flex-col rounded-xl border border-border bg-surface">
	<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
		<div class="min-w-0">
			<p class="text-[11px] font-semibold tracking-wider text-accent uppercase">Case Study</p>
			<h2 class="truncate text-sm font-semibold text-text">
				{caseStudy.title.en}
			</h2>
			{#if showVi && caseStudy.title.vi && caseStudy.title.vi !== caseStudy.title.en}
				<p class="truncate text-xs text-accent/90">{caseStudy.title.vi}</p>
			{/if}
		</div>
		<button
			type="button"
			aria-expanded={!collapsed}
			onclick={() => (collapsed = !collapsed)}
			class="cursor-pointer rounded-md border border-border bg-bg px-2.5 py-1 text-xs font-medium text-text-muted transition-colors hover:bg-surface-hover hover:text-text focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none"
		>
			{collapsed ? 'Show' : 'Hide'}
		</button>
	</div>

	{#if !collapsed}
		{#if caseStudy.sections.length > 0}
			<div
				role="tablist"
				aria-label="Case study sections"
				class="flex flex-wrap gap-1 border-b border-border bg-bg/50 px-3 py-2"
			>
				{#each caseStudy.sections as section (section.id)}
					{@const isActive = activeSection?.id === section.id}
					<button
						type="button"
						role="tab"
						id={`cs-tab-${section.id}`}
						aria-selected={isActive}
						aria-controls={`cs-panel-${section.id}`}
						onclick={() => (selectedSectionId = section.id)}
						class={[
							'cursor-pointer rounded-md px-2.5 py-1 text-xs font-medium transition-colors focus-visible:ring-2 focus-visible:ring-accent focus-visible:outline-none',
							isActive
								? 'bg-accent text-white'
								: 'text-text-muted hover:bg-surface-hover hover:text-text'
						]}
					>
						<span>{section.title.en}</span>
						{#if showVi && section.title.vi && section.title.vi !== section.title.en}
							<span class={isActive ? 'text-white/80' : 'text-accent/90'}>
								· {section.title.vi}
							</span>
						{/if}
					</button>
				{/each}
			</div>
		{/if}

		{#if activeSection}
			<div
				role="tabpanel"
				id={`cs-panel-${activeSection.id}`}
				aria-labelledby={`cs-tab-${activeSection.id}`}
				class="space-y-3 p-4 text-sm leading-relaxed text-text"
			>
				<RichHtml html={activeSection.content.en} />
				{#if showVi && activeSection.content.vi && activeSection.content.vi !== activeSection.content.en}
					<RichHtml
						html={activeSection.content.vi}
						class="rounded-lg border border-accent/20 bg-accent/5 px-3 py-2.5 text-xs leading-relaxed text-accent/90"
					/>
				{/if}
			</div>
		{/if}
	{/if}
</aside>
