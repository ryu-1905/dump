import tailwindcss from '@tailwindcss/vite';
import adapter from '@sveltejs/adapter-node';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig, loadEnv } from 'vite';

const parsePort = (raw: string | undefined): number => {
	const port = Number(raw?.trim());
	if (!Number.isInteger(port) || port < 1 || port > 65535) {
		throw new Error(
			`FRONTEND_PORT must be an integer between 1 and 65535, got ${JSON.stringify(raw)}`
		);
	}
	return port;
};

export default defineConfig(({ command, mode }) => {
	const env = loadEnv(mode, '..', '');
	const port = command === 'serve' ? parsePort(env.FRONTEND_PORT) : 5173;

	return {
		server: { port, strictPort: true },
		preview: { port, strictPort: true },
		plugins: [
			tailwindcss(),
			sveltekit({
				env: {
					dir: '..'
				},
				compilerOptions: {
					// Force runes mode for the project, except for libraries. Can be removed in svelte 6.
					runes: ({ filename }) =>
						filename.split(/[/\\]/).includes('node_modules') ? undefined : true
				},

				// Build standalone Node.js server into `build/` (`node build`).
				adapter: adapter({ envPrefix: 'FRONTEND_' })
			})
		]
	};
});
