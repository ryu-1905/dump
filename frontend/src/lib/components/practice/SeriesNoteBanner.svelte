<script lang="ts">
	interface Props {
		noteEn: string;
		noteVi?: string | null;
		showVi: boolean;
		expanded: boolean;
		ontoggle: () => void;
	}

	let { noteEn, noteVi = null, showVi, expanded, ontoggle }: Props = $props();
</script>

<div
	role="note"
	class="rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-3 text-xs leading-relaxed text-amber-200"
>
	<div class="flex flex-wrap items-start justify-between gap-2">
		<div class="flex items-start gap-2.5">
			<span class="mt-0.5 text-sm leading-none text-amber-300" aria-hidden="true">⚠</span>
			<div class="space-y-0.5">
				<p class="font-semibold text-amber-300">
					{showVi
						? 'Câu hỏi theo chuỗi — Không thể quay lại (No Return)'
						: 'Series Question — No Return'}
				</p>
				<p class="text-amber-200/85">
					{showVi
						? 'Cùng kịch bản nhưng mỗi câu có một giải pháp riêng — hãy chú ý kỹ phần Solution.'
						: 'Same scenario, unique proposed solution — pay close attention to the Solution section.'}
				</p>
			</div>
		</div>
		<button
			type="button"
			aria-expanded={expanded}
			onclick={ontoggle}
			class="shrink-0 cursor-pointer rounded-md border border-amber-500/40 bg-amber-500/15 px-2.5 py-1 text-[11px] font-medium text-amber-200 transition-colors hover:bg-amber-500/25 focus-visible:ring-2 focus-visible:ring-amber-400 focus-visible:outline-none"
		>
			{expanded ? (showVi ? 'Thu gọn' : 'Hide note') : showVi ? 'Xem đầy đủ' : 'Full note'}
		</button>
	</div>
	{#if expanded}
		<div class="mt-2.5 space-y-2 border-t border-amber-500/25 pt-2.5">
			<p class="whitespace-pre-line text-amber-100/90">{noteEn}</p>
			{#if showVi && noteVi}
				<p class="whitespace-pre-line text-amber-200/80">{noteVi}</p>
			{/if}
		</div>
	{/if}
</div>
