<script lang="ts">
	import RichHtml from '#lib/components/practice/RichHtml.svelte';
	import SeriesNoteBanner from '#lib/components/practice/SeriesNoteBanner.svelte';
	import type { QuestionSeries } from '#lib/types/exam';

	const SERIES_NOTE_EN =
		'Note: This question is part of a series of questions that present the same scenario. Each question in the series contains a unique solution that might meet the stated goals. Some question sets might have more than one correct solution, while others might not have a correct solution.\nAfter you answer a question in this section, you will NOT be able to return to it. As a result, these questions will not appear in the review screen.';
	const SERIES_NOTE_VI =
		'Lưu ý: Câu hỏi này là một phần của loạt câu hỏi trình bày cùng một tình huống. Mỗi câu hỏi trong loạt câu hỏi chứa một giải pháp riêng có thể đáp ứng các mục tiêu đã nêu. Một số bộ câu hỏi có thể có nhiều hơn một giải pháp đúng, trong khi những bộ khác có thể không có giải pháp nào đúng.\nSau khi bạn trả lời một câu hỏi trong phần này, bạn sẽ KHÔNG thể quay lại câu hỏi đó. Do đó, các câu hỏi này sẽ không xuất hiện trên màn hình xem lại.';

	interface Props {
		series: QuestionSeries;
		showVi: boolean;
	}

	let { series, showVi }: Props = $props();

	let collapsed = $state(false);
	let noteExpanded = $state(false);
</script>

<aside class="flex h-fit flex-col rounded-xl border border-border bg-surface">
	<div class="flex items-center justify-between gap-2 border-b border-border px-4 py-3">
		<div class="min-w-0">
			<p class="text-[11px] font-semibold tracking-wider text-amber-300 uppercase">Yes/No Series</p>
			<h2 class="truncate text-sm font-semibold text-text">
				{series.title.en}
			</h2>
			{#if showVi && series.title.vi && series.title.vi !== series.title.en}
				<p class="truncate text-xs text-accent/90">{series.title.vi}</p>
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
		<div class="space-y-3 p-4 text-sm leading-relaxed text-text">
			<SeriesNoteBanner
				noteEn={SERIES_NOTE_EN}
				noteVi={SERIES_NOTE_VI}
				{showVi}
				expanded={noteExpanded}
				ontoggle={() => (noteExpanded = !noteExpanded)}
			/>

			{#if series.scenario}
				<RichHtml html={series.scenario.en} />
				{#if showVi && series.scenario.vi && series.scenario.vi !== series.scenario.en}
					<RichHtml
						html={series.scenario.vi}
						class="rounded-lg border border-accent/20 bg-accent/5 px-3 py-2.5 text-xs leading-relaxed text-accent/90"
					/>
				{/if}
			{/if}
		</div>
	{/if}
</aside>
