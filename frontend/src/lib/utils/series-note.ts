const EN_SERIES_NOTE_RE =
	/^\s*(Note:\s*This question is part of a series of questions[\s\S]*?review screen\.)(?:\s*\r?\n+|\s+)/i;

const VI_SERIES_NOTE_RE =
	/^\s*(Lưu ý:\s*[^\r\n]*?[\r\n]+[^\r\n]*?xem lại[^\r\n]*?\.)(?:\s*\r?\n+|\s+)/i;

export interface SeriesPromptParts {
	note: string | null;
	body: string;
}

/**
 * Separates Microsoft's repeated-scenario ("part of a series of questions")
 * preamble from the rest of the question prompt so the UI can highlight it.
 */
export function splitSeriesNote(text: string): SeriesPromptParts {
	const enMatch = EN_SERIES_NOTE_RE.exec(text);
	if (enMatch) {
		return {
			note: enMatch[1].trim(),
			body: text.slice(enMatch[0].length).trimStart()
		};
	}

	const viMatch = VI_SERIES_NOTE_RE.exec(text);
	if (viMatch) {
		return {
			note: viMatch[1].trim(),
			body: text.slice(viMatch[0].length).trimStart()
		};
	}

	return { note: null, body: text };
}
