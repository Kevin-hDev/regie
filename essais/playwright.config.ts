// Les essais d'écran, dans un navigateur sans fenêtre. Vite sert la planche et les écrans au banc joué ; les essais « reel- » lancent chacun le vrai banc.
import { existsSync, readdirSync } from 'node:fs';
import { homedir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium, defineConfig } from '@playwright/test';
import { DEJA_LUES } from './dejaLues.ts';

const PORT = process.env.REGIE_PORT ?? '5178';
const RACINE = path.join(path.dirname(fileURLToPath(import.meta.url)), '..');

// Provisoire, sur Mac : tant que la version attendue par Playwright n'est pas installée, le navigateur sans fenêtre déjà
// présent sert à sa place. Disparaît avec `npx playwright install chromium-headless-shell`.
function navigateurPresent(): string | undefined {
	const cache = path.join(homedir(), 'Library', 'Caches', 'ms-playwright');
	const attendu = chromium.executablePath().match(/chromium-(\d+)/)?.[1];
	if (!existsSync(cache) || existsSync(path.join(cache, `chromium_headless_shell-${attendu}`))) return undefined;
	const present = readdirSync(cache).filter((nom) => nom.startsWith('chromium_headless_shell-')).sort().at(-1);
	return present && path.join(cache, present, `chrome-headless-shell-mac-${process.arch === 'arm64' ? 'arm64' : 'x64'}`, 'chrome-headless-shell');
}

export default defineConfig({
	testDir: '.',
	testMatch: '**/*.spec.ts',
	outputDir: path.join(RACINE, '.cache', 'essais', `resultats-${PORT}`),
	timeout: 30_000,
	forbidOnly: true,
	reporter: 'line',
	use: {
		baseURL: `http://127.0.0.1:${PORT}`,
		viewport: { width: 1280, height: 800 },
		locale: 'fr-FR',
		// Le thème d'une Régie neuve. REGIE_THEME=light rejoue tout en clair, contrastes compris.
		colorScheme: process.env.REGIE_THEME === 'light' ? 'light' : 'dark',
		storageState: { cookies: [], origins: [{ origin: `http://127.0.0.1:${PORT}`, localStorage: [DEJA_LUES] }] },
		// Sans écran, le navigateur cache les barres de défilement : les essais jugeraient une autre mise en page que la vraie.
		launchOptions: { executablePath: navigateurPresent(), ignoreDefaultArgs: ['--hide-scrollbars'], args: ['--mute-audio'] },
	},
	webServer: { command: 'npx --no-install vite --config ecrans/vite.config.ts', cwd: RACINE, url: `http://127.0.0.1:${PORT}`, reuseExistingServer: false, timeout: 60_000 },
});
