export const safeHttpUrl = (href: string | null | undefined): string | null => {
	if (!href) return null;
	const trimmed = href.trim();
	if (!trimmed) return null;
	try {
		const parsed = new URL(trimmed);
		return parsed.protocol === 'http:' || parsed.protocol === 'https:' ? parsed.href : null;
	} catch {
		return null;
	}
};

const resolveGoogleDriveImageUrl = (parsed: URL): string | null => {
	let fileId: string | null = null;
	const fileMatch = /^\/file\/d\/([a-zA-Z0-9_-]+)/.exec(parsed.pathname);
	if (fileMatch) {
		fileId = fileMatch[1];
	} else if (
		parsed.pathname === '/open' ||
		parsed.pathname === '/uc' ||
		parsed.pathname === '/thumbnail'
	) {
		fileId = parsed.searchParams.get('id');
	}
	return fileId && /^[a-zA-Z0-9_-]{10,}$/.test(fileId)
		? `https://lh3.googleusercontent.com/d/${fileId}`
		: null;
};

export const resolveImageUrl = (href: string | null | undefined): string | null => {
	const safe = safeHttpUrl(href);
	if (!safe) return null;
	try {
		const parsed = new URL(safe);
		if (parsed.hostname.toLowerCase() === 'drive.google.com') {
			return resolveGoogleDriveImageUrl(parsed) ?? safe;
		}
		return safe;
	} catch {
		return null;
	}
};

const NAMED_ENTITIES: Readonly<Record<string, string>> = {
	amp: '&',
	lt: '<',
	gt: '>',
	quot: '"',
	apos: "'",
	nbsp: '\u00A0',
	mdash: '—',
	ndash: '–'
};

export const decodeEntities = (text: string): string =>
	text.replace(/&(#x[0-9a-f]+|#\d+|[a-z]+);/gi, (match, body: string) => {
		const lower = body.toLowerCase();
		if (lower.startsWith('#x')) {
			const cp = Number.parseInt(lower.slice(2), 16);
			return Number.isFinite(cp) && cp > 0 && cp <= 0x10ffff ? String.fromCodePoint(cp) : match;
		}
		if (lower.startsWith('#')) {
			const cp = Number.parseInt(lower.slice(1), 10);
			return Number.isFinite(cp) && cp > 0 && cp <= 0x10ffff ? String.fromCodePoint(cp) : match;
		}
		return NAMED_ENTITIES[lower] ?? match;
	});
