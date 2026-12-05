import { post, put, USE_MOCK_API } from '#lib/api/client';
import type { ClientInfoResponse } from '#lib/types/client';
import { generateLocalClientId, readStoredClientId } from '#lib/utils/client-id';

export const registerClient = async (candidateId?: string): Promise<ClientInfoResponse> => {
	if (USE_MOCK_API) {
		return { clientId: candidateId ?? readStoredClientId() ?? generateLocalClientId() };
	}
	return post<ClientInfoResponse>('/client/register', undefined, { skipClientReady: true });
};

export const ensureClient = async (clientId: string): Promise<ClientInfoResponse> => {
	if (USE_MOCK_API) {
		return { clientId };
	}
	return post<ClientInfoResponse>('/client/exist', undefined, {
		headers: { 'X-Client-Id': clientId },
		skipClientReady: true
	});
};

export const renameClientId = async (newClientId: string): Promise<ClientInfoResponse> => {
	if (USE_MOCK_API) {
		return { clientId: newClientId };
	}
	return put<ClientInfoResponse>('/client/id', { newClientId });
};

export const syncClientId = async (targetClientId: string): Promise<ClientInfoResponse> => {
	if (USE_MOCK_API) {
		return { clientId: targetClientId };
	}
	return post<ClientInfoResponse>('/client/sync', { targetClientId });
};
