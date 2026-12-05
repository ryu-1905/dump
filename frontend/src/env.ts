import { defineEnvVars } from '@sveltejs/kit/env';

export const variables = defineEnvVars({
	PUBLIC_TEST_FLAG: {
		public: true,
		description:
			'Set to "Y" to return mock data instead of calling the Rust backend API (use "N" for real backend)',
		schema: (value): 'Y' | 'N' => {
			if (value !== 'Y' && value !== 'N') {
				throw new Error(
					`PUBLIC_TEST_FLAG must be "Y" or "N", got ${value === undefined ? 'undefined' : JSON.stringify(value)}`
				);
			}
			return value;
		}
	},
	PUBLIC_API_BASE_URL: {
		public: true,
		description: 'Base URL of the Rust backend API',
		schema: (value): string => {
			const trimmed = value?.trim();
			if (!trimmed) {
				throw new Error('PUBLIC_API_BASE_URL is required and must not be empty');
			}

			let parsed: URL;
			try {
				parsed = new URL(trimmed);
			} catch {
				throw new Error(`PUBLIC_API_BASE_URL must be a valid URL, got ${JSON.stringify(value)}`);
			}

			if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') {
				throw new Error(
					`PUBLIC_API_BASE_URL must use http:// or https://, got ${JSON.stringify(value)}`
				);
			}

			return trimmed.replace(/\/+$/, '');
		}
	}
});
