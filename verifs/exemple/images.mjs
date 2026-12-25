// Les images d'une scène, prises une à une dans un navigateur sans fenêtre.
import { readFileSync } from 'node:fs';
import { chromium } from '@playwright/test';
import essais from '../../essais/playwright.config.ts';
import { HAUTEUR, LARGEUR } from './dessins.mjs';

export const PAR_SECONDE = 30;
const POLICE = readFileSync(new URL('../../ecrans/public/polices/InterVariable.woff2', import.meta.url)).toString('base64');
const PAGE = `<!doctype html><style>
@font-face { font-family: Dessin; src: url(data:font/woff2;base64,${POLICE}); font-weight: 100 900; }
body { margin: 0; } svg { display: block; font-family: Dessin; text-rendering: geometricPrecision; }
</style><p style="font-family: Dessin; position: absolute">.</p>`;

/** Donne `prendre(scene, seconde, reglages)`, puis referme le navigateur. */
export async function avecPhotographe(faire) {
	const navigateur = await chromium.launch(essais.use.launchOptions);
	try {
		const page = await navigateur.newPage({ viewport: { width: LARGEUR, height: HAUTEUR } });
		await page.setContent(PAGE);
		await page.evaluate(() => document.fonts.ready);
		return await faire(async (scene, t, reglages = { type: 'png' }) => {
			const image = `<svg xmlns="http://www.w3.org/2000/svg" width="${LARGEUR}" height="${HAUTEUR}" viewBox="0 0 ${LARGEUR} ${HAUTEUR}"><rect width="100%" height="100%" fill="${scene.fond}"/>${scene.dessiner(t)}</svg>`;
			await page.evaluate((contenu) => { document.body.innerHTML = contenu; }, image);
			return page.screenshot(reglages);
		});
	} finally {
		await navigateur.close();
	}
}
