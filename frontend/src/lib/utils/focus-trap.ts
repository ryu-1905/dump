const FOCUSABLE_SELECTOR =
	'a[href], button:not([disabled]), textarea:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])';

const overlayStack: symbol[] = [];

export const createOverlayGuard = () => {
	const token = Symbol();
	overlayStack.push(token);
	return {
		isTop: () => overlayStack.at(-1) === token,
		release: () => {
			const idx = overlayStack.lastIndexOf(token);
			if (idx !== -1) overlayStack.splice(idx, 1);
		}
	};
};

export const getFocusableElements = (container: HTMLElement | null): HTMLElement[] => {
	if (!container) return [];
	return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
		(el) => el.getClientRects().length > 0
	);
};

export const trapTabKey = (event: KeyboardEvent, container: HTMLElement | null): void => {
	if (event.key !== 'Tab' || !container) return;
	const focusable = getFocusableElements(container);
	if (focusable.length === 0) {
		event.preventDefault();
		container.focus();
		return;
	}
	const first = focusable[0];
	const last = focusable[focusable.length - 1];
	const active = document.activeElement;
	const inside = active instanceof HTMLElement && container.contains(active);

	if (!inside) {
		event.preventDefault();
		(event.shiftKey ? last : first).focus();
		return;
	}
	if (event.shiftKey && (active === first || active === container)) {
		event.preventDefault();
		last.focus();
	} else if (!event.shiftKey && active === last) {
		event.preventDefault();
		first.focus();
	}
};
