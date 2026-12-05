type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';

export type HttpHeaders =
	| Headers
	| ({
			'X-Client-Id'?: string;
	  } & Record<string, string>);

export interface HttpResponse<T = object> {
	readonly code: number;
	readonly content?: T;
	readonly error?: string;
}

export interface HttpRequestOptions {
	readonly params?: Readonly<Record<string, unknown>>;
	readonly headers?: HttpHeaders;
	readonly signal?: AbortSignal;
}

const setParamsUrl = (url: URL, params?: Readonly<Record<string, unknown>>): URL => {
	if (params) {
		for (const [key, value] of Object.entries(params)) {
			if (typeof value === 'string' && value.length > 0) {
				url.searchParams.set(key, value);
			} else if (typeof value === 'number' && Number.isFinite(value)) {
				url.searchParams.set(key, String(value));
			} else if (typeof value === 'boolean') {
				url.searchParams.set(key, String(value));
			}
		}
	}
	return url;
};

const extractErrorMessage = async (res: Response): Promise<string | undefined> => {
	let raw: string;
	try {
		raw = (await res.text()).trim();
	} catch {
		return undefined;
	}
	if (!raw) return undefined;
	try {
		const parsed: unknown = JSON.parse(raw);
		if (
			typeof parsed === 'object' &&
			parsed !== null &&
			'error' in parsed &&
			typeof parsed.error === 'string' &&
			parsed.error.trim().length > 0
		) {
			return parsed.error.trim();
		}
	} catch {
		// Non-JSON error body; fall back to trimmed raw text below.
	}
	return raw.slice(0, 200);
};

const request = async <T = object>(
	method: HttpMethod,
	baseUrl: string,
	body?: object,
	options: HttpRequestOptions = {}
): Promise<HttpResponse<T>> => {
	const url = setParamsUrl(new URL(baseUrl), options.params);

	const res = await fetch(url, {
		method,
		headers: options.headers,
		body: body === undefined ? undefined : JSON.stringify(body),
		signal: options.signal
	});

	if (res.ok) {
		if (res.status === 204) {
			return { code: res.status };
		}
		const text = await res.text();
		if (!text) {
			return { code: res.status };
		}
		try {
			return {
				code: res.status,
				content: JSON.parse(text) as T
			};
		} catch {
			return {
				code: res.status,
				error: 'Invalid JSON response from server'
			};
		}
	}

	return {
		code: res.status,
		error: await extractErrorMessage(res)
	};
};

export const get = <T = object>(
	url: string,
	options?: HttpRequestOptions
): Promise<HttpResponse<T>> => request<T>('GET', url, undefined, options);

export const post = <T = object>(
	url: string,
	body?: object,
	options?: HttpRequestOptions
): Promise<HttpResponse<T>> => request<T>('POST', url, body, options);

export const put = <T = object>(
	url: string,
	body?: object,
	options?: HttpRequestOptions
): Promise<HttpResponse<T>> => request<T>('PUT', url, body, options);

export const patch = <T = object>(
	url: string,
	body?: object,
	options?: HttpRequestOptions
): Promise<HttpResponse<T>> => request<T>('PATCH', url, body, options);

export const del = <T = object>(
	url: string,
	options?: HttpRequestOptions
): Promise<HttpResponse<T>> => request<T>('DELETE', url, undefined, options);
