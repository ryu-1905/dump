import { PUBLIC_API_BASE_URL, PUBLIC_TEST_FLAG } from '$app/env/public';
import * as http from '#lib/api/http';
import type { HttpHeaders, HttpRequestOptions, HttpResponse } from '#lib/api/http';
import type { ClientInfoResponse } from '#lib/types/client';
import { generateLocalClientId, readStoredClientId, setClientId } from '#lib/utils/client-id';

export const USE_MOCK_API = PUBLIC_TEST_FLAG === 'Y';

export interface ApiError extends Error {
	readonly name: 'ApiError';
	readonly status: number;
}

export const createApiError = (status: number, message?: string): ApiError =>
	Object.assign(new Error(message?.trim() || `API error ${status}`, { cause: status }), {
		name: 'ApiError' as const,
		status
	});

export const isApiError = (err: unknown): err is ApiError =>
	err instanceof Error &&
	err.name === 'ApiError' &&
	'status' in err &&
	typeof err.status === 'number';

export interface ApiRequestOptions {
	readonly params?: Readonly<Record<string, unknown>>;
	readonly headers?: HttpHeaders;
	readonly signal?: AbortSignal;
	readonly skipClientReady?: boolean;
}

let pendingClientReady: Promise<string> | null = null;

export const ensureClientIdReady = async (): Promise<string> => {
	const existing = readStoredClientId();
	if (existing) return existing;

	if (USE_MOCK_API) {
		const id = generateLocalClientId();
		setClientId(id);
		return id;
	}

	if (!pendingClientReady) {
		pendingClientReady = (async () => {
			try {
				const res = await http.post<ClientInfoResponse>(`${PUBLIC_API_BASE_URL}/client/register`);
				if (res.content?.clientId) {
					setClientId(res.content.clientId);
					return res.content.clientId;
				}
			} catch {
				// Fall back to local UUID if backend is unreachable.
			}
			const fallback = readStoredClientId() ?? generateLocalClientId();
			setClientId(fallback);
			return fallback;
		})().finally(() => {
			pendingClientReady = null;
		});
	}

	return pendingClientReady;
};

const buildHeaders = async (hasBody: boolean, options?: ApiRequestOptions): Promise<Headers> => {
	const merged = new Headers(options?.headers);
	if (hasBody && !merged.has('Content-Type')) {
		merged.set('Content-Type', 'application/json');
	}
	if (!merged.has('X-Client-Id') && !options?.skipClientReady) {
		const clientId = await ensureClientIdReady();
		if (clientId) {
			merged.set('X-Client-Id', clientId);
		}
	}
	return merged;
};

const unwrap = <T>(res: HttpResponse<T>): T => {
	if (res.code < 200 || res.code >= 300 || res.content === undefined) {
		throw createApiError(res.code, res.error);
	}
	return res.content;
};

const toHttpOptions = async (
	hasBody: boolean,
	options?: ApiRequestOptions
): Promise<HttpRequestOptions> => ({
	params: options?.params,
	signal: options?.signal,
	headers: await buildHeaders(hasBody, options)
});

export const get = async <T>(path: string, options?: ApiRequestOptions): Promise<T> =>
	unwrap(await http.get<T>(`${PUBLIC_API_BASE_URL}${path}`, await toHttpOptions(false, options)));

export const post = async <T>(
	path: string,
	body?: object,
	options?: ApiRequestOptions
): Promise<T> =>
	unwrap(
		await http.post<T>(
			`${PUBLIC_API_BASE_URL}${path}`,
			body,
			await toHttpOptions(body !== undefined, options)
		)
	);

export const put = async <T>(
	path: string,
	body?: object,
	options?: ApiRequestOptions
): Promise<T> =>
	unwrap(
		await http.put<T>(
			`${PUBLIC_API_BASE_URL}${path}`,
			body,
			await toHttpOptions(body !== undefined, options)
		)
	);

export const patch = async <T>(
	path: string,
	body?: object,
	options?: ApiRequestOptions
): Promise<T> =>
	unwrap(
		await http.patch<T>(
			`${PUBLIC_API_BASE_URL}${path}`,
			body,
			await toHttpOptions(body !== undefined, options)
		)
	);

export const del = async <T>(path: string, options?: ApiRequestOptions): Promise<T> =>
	unwrap(await http.del<T>(`${PUBLIC_API_BASE_URL}${path}`, await toHttpOptions(false, options)));
