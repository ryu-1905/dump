const ALLOWED_TAGS = new Set([
	'a',
	'b',
	'blockquote',
	'br',
	'code',
	'del',
	'div',
	'em',
	'figcaption',
	'figure',
	'h1',
	'h2',
	'h3',
	'h4',
	'h5',
	'h6',
	'hr',
	'i',
	'img',
	'li',
	'ol',
	'p',
	'pre',
	's',
	'span',
	'strong',
	'sub',
	'sup',
	'table',
	'tbody',
	'td',
	'th',
	'thead',
	'tr',
	'u',
	'ul'
]);

const STRIP_CONTENT_TAGS = new Set(['script', 'style', 'iframe', 'object', 'embed', 'svg', 'math']);

const GLOBAL_ATTRS = new Set(['class', 'title', 'dir', 'lang']);
const TAG_ATTRS: Readonly<Record<string, ReadonlySet<string>>> = {
	a: new Set(['href', 'target', 'rel']),
	img: new Set(['src', 'alt', 'width', 'height', 'loading']),
	td: new Set(['colspan', 'rowspan', 'align']),
	th: new Set(['colspan', 'rowspan', 'align', 'scope']),
	ol: new Set(['start', 'type'])
};

const isSafeUrl = (raw: string, allowRelativeImage: boolean): boolean => {
	const trimmed = raw.trim();
	if (!trimmed) return false;
	if (allowRelativeImage && trimmed.startsWith('/image/')) return true;
	try {
		const parsed = new URL(trimmed);
		return parsed.protocol === 'http:' || parsed.protocol === 'https:';
	} catch {
		return false;
	}
};

const rewriteImageSrc = (src: string, apiBase: string): string =>
	src.startsWith('/image/') ? `${apiBase}${src}` : src;

const fallbackRegexSanitize = (html: string, apiBase: string): string =>
	html
		.replace(
			/<\s*(script|style|iframe|object|embed|svg|math|template|form)\b[^>]*>[\s\S]*?(?:<\s*\/\s*\1\s*>|$)/gi,
			''
		)
		.replace(/<\/?\s*(script|style|iframe|object|embed|svg|math|template|form)\b[^>]*>/gi, '')
		.replace(/\s(?:on[a-z]+|srcdoc)\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)/gi, '')
		.replace(
			/(href|src)\s*=\s*(?:(["'])\s*(?:javascript|data|vbscript)\s*:[^"']*\2|(?:javascript|data|vbscript)\s*:[^\s>]+)/gi,
			'$1="#"'
		)
		.replace(
			/\bsrc\s*=\s*(["'])\s*(\/image\/[^"']*)\1/gi,
			(_m, q: string, path: string) => `src=${q}${apiBase}${path}${q}`
		);

/**
 * Sanitizes seeded HTML using an allowlist and rewrites `/image/...` sources safely.
 * Uses `DOMParser` in the browser and falls back to regex stripping during SSR.
 */
export const sanitizeExamHtml = (html: string, apiBase: string): string => {
	const cleanBase = apiBase.replace(/\/+$/, '');
	if (typeof DOMParser === 'undefined') {
		return fallbackRegexSanitize(html, cleanBase);
	}

	const doc = new DOMParser().parseFromString(html, 'text/html');

	const cleanNode = (node: Node): void => {
		for (const child of Array.from(node.childNodes)) {
			if (child.nodeType === Node.COMMENT_NODE) {
				child.remove();
				continue;
			}
			if (!(child instanceof Element)) continue;
			const el = child;
			const tag = el.tagName.toLowerCase();

			if (STRIP_CONTENT_TAGS.has(tag)) {
				el.remove();
				continue;
			}
			if (!ALLOWED_TAGS.has(tag)) {
				cleanNode(el);
				const frag = doc.createDocumentFragment();
				while (el.firstChild) frag.appendChild(el.firstChild);
				el.replaceWith(frag);
				continue;
			}

			const allowedForTag = TAG_ATTRS[tag];
			for (const attr of Array.from(el.attributes)) {
				const name = attr.name.toLowerCase();
				if (name.startsWith('on') || (!GLOBAL_ATTRS.has(name) && !allowedForTag?.has(name))) {
					el.removeAttribute(attr.name);
					continue;
				}
				if (name === 'href' && !isSafeUrl(attr.value, false)) {
					el.removeAttribute(attr.name);
				} else if (name === 'src') {
					if (!isSafeUrl(attr.value, true)) {
						el.removeAttribute(attr.name);
					} else {
						el.setAttribute('src', rewriteImageSrc(attr.value.trim(), cleanBase));
					}
				}
			}

			if (tag === 'a' && el.hasAttribute('href')) {
				el.setAttribute('target', '_blank');
				el.setAttribute('rel', 'noopener noreferrer');
			}

			cleanNode(el);
		}
	};

	cleanNode(doc.body);
	return doc.body.innerHTML;
};
