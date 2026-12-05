export const CLIENT_ID_KEY = 'dump_client_id';

const generateFallbackUuid = (): string => {
	const bytes = new Uint8Array(16);
	crypto.getRandomValues(bytes);
	bytes[6] = (bytes[6] & 0x0f) | 0x40;
	bytes[8] = (bytes[8] & 0x3f) | 0x80;
	const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
	return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(16, 20)}-${hex.slice(20)}`;
};

export const generateLocalClientId = (): string =>
	typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function'
		? crypto.randomUUID()
		: generateFallbackUuid();

export const readStoredClientId = (): string | null => {
	if (typeof window === 'undefined') return null;
	try {
		const raw = window.localStorage.getItem(CLIENT_ID_KEY)?.trim();
		return raw ? raw : null;
	} catch {
		return null;
	}
};

export const setClientId = (clientId: string): void => {
	if (typeof window === 'undefined') return;
	try {
		window.localStorage.setItem(CLIENT_ID_KEY, clientId.trim());
	} catch {
		// Ignore storage quota / privacy mode errors.
	}
};
