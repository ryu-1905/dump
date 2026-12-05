export interface EditResult {
	readonly value: string;
	readonly selStart: number;
	readonly selEnd: number;
}

const getLineRange = (text: string, start: number, end: number) => {
	const lineStart = start <= 0 ? 0 : text.lastIndexOf('\n', start - 1) + 1;
	const effectiveEnd = end > start && text[end - 1] === '\n' ? end - 1 : end;
	const nextNewline = text.indexOf('\n', effectiveEnd);
	const lineEnd = nextNewline === -1 ? text.length : nextNewline;
	return { lineStart, lineEnd };
};

export const wrapSelectionText = (
	text: string,
	start: number,
	end: number,
	prefix: string,
	suffix: string,
	maxlength: number
): EditResult | null => {
	if (end <= start) return null;
	const selected = text.slice(start, end);
	const next = text.slice(0, start) + prefix + selected + suffix + text.slice(end);
	if (next.length > maxlength) return null;
	return {
		value: next,
		selStart: start + prefix.length,
		selEnd: end + prefix.length
	};
};

export const transformLinesText = (
	text: string,
	start: number,
	end: number,
	lineMapper: (line: string, allMatch: boolean) => string,
	allCheck: (lines: readonly string[]) => boolean,
	maxlength: number
): EditResult => {
	const { lineStart, lineEnd } = getLineRange(text, start, end);
	const block = text.slice(lineStart, lineEnd);
	const lines = block.split('\n');
	const allMatch = allCheck(lines);
	const updatedLines = lines.map((line) => lineMapper(line, allMatch));
	const replacement = updatedLines.join('\n');
	const next = text.slice(0, lineStart) + replacement + text.slice(lineEnd);
	if (next.length > maxlength) {
		return { value: text, selStart: start, selEnd: end };
	}

	const firstDelta = updatedLines[0].length - lines[0].length;
	const totalDelta = replacement.length - block.length;
	const nextStart = Math.max(lineStart, start + firstDelta);
	const nextEnd = Math.max(nextStart, end + totalDelta);
	return { value: next, selStart: nextStart, selEnd: nextEnd };
};

export const cycleHeadingLine = (line: string): string => {
	const m = /^(#{1,3})\s+(.*)$/.exec(line);
	if (!m) return `# ${line}`;
	return m[1].length < 3 ? `${'#'.repeat(m[1].length + 1)} ${m[2]}` : m[2];
};

export const toggleBulletLine = (line: string, allBullets: boolean): string =>
	allBullets ? line.replace(/^-\s+/, '') : line.startsWith('- ') ? line : `- ${line}`;

export const toggleQuoteLine = (line: string, allQuoted: boolean): string =>
	allQuoted ? line.replace(/^>\s?/, '') : `> ${line}`;

export const escapeMarkdownLinkLabel = (label: string): string => label.replace(/([[\]])/g, '\\$1');

export const encodeMarkdownUrl = (url: string): string =>
	url.replace(/\(/g, '%28').replace(/\)/g, '%29');
