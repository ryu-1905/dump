<script lang="ts">
	import Button from '#lib/components/ui/Button.svelte';
	import Modal from '#lib/components/ui/Modal.svelte';

	interface Props {
		unansweredCount: number;
		showVi: boolean;
		oncancel: () => void;
		onconfirm: () => void;
	}

	let { unansweredCount, showVi, oncancel, onconfirm }: Props = $props();
</script>

<Modal labelledBy="submit-mock-confirm-title" onclose={oncancel} class="space-y-4">
	<h2 id="submit-mock-confirm-title" class="text-base font-semibold text-text">
		{showVi ? 'Xác nhận nộp bài' : 'Submit Mock Exam?'}
	</h2>
	<p class="text-sm leading-relaxed text-text-muted">
		{#if unansweredCount === 0}
			{showVi ? 'Bạn đã hoàn thành tất cả câu hỏi. Nộp bài ngay?' : 'Submit your mock exam now?'}
		{:else}
			{showVi ? 'Bạn còn ' : 'You still have '}
			<strong class="text-text">{unansweredCount}</strong>
			{showVi ? ' câu chưa trả lời. Vẫn nộp bài?' : ' unanswered question(s). Submit anyway?'}
		{/if}
	</p>
	<div class="flex items-center justify-end gap-2.5 pt-2">
		<Button variant="secondary" onclick={oncancel}>
			{showVi ? 'Quay lại làm tiếp' : 'Cancel'}
		</Button>
		<Button variant="primary" onclick={onconfirm}>
			{showVi ? 'Vẫn nộp bài' : 'Submit anyway'}
		</Button>
	</div>
</Modal>
