import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import { defineConfig, type Plugin } from 'vite';

// Le serveur de travail de Vite pose un script et des styles en ligne : la règle de contenu ne vaut que pour la page construite.
const sansRegleAuTravail = (): Plugin => ({
	name: 'sans-regle-de-contenu-au-travail',
	apply: 'serve',
	transformIndexHtml: (page) => page.replace(/<meta http-equiv="Content-Security-Policy"[^>]*>\n/, ''),
});

// Plusieurs essais peuvent tourner à la fois, chacun sur son port.
const port = Number(process.env.REGIE_PORT ?? 5178);

// Seul index.html est construit : la planche n'est jamais livrée.
export default defineConfig({
	root: fileURLToPath(new URL('.', import.meta.url)),
	base: './',
	plugins: [react(), sansRegleAuTravail()],
	server: { host: '127.0.0.1', port, strictPort: true }, cacheDir: `../.cache/vite-${port}`,
	// Découverte en cours d'essai, une brique recharge la page sous l'essai : seul l'éditeur importe celle-ci.
	optimizeDeps: { include: ['mediabunny'] },
	build: { outDir: '../dist', emptyOutDir: true, assetsInlineLimit: 0, modulePreload: { polyfill: false }, target: 'es2023' },
});
