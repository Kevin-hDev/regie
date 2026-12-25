// Les idées, les chiffres et les relevés, à la largeur normale et à la plus étroite de l'appli : des images à regarder, et un contrôle d'accessibilité.
import { expect, test, type Page } from '@playwright/test';
import { RELEVES, banc } from './ideesDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { bouton } from './videoDonnees.ts';

test.use({ timezoneId: 'Europe/Paris' });

const ouvrirActions = async (page: Page, entree: string) => {
	await page.getByRole('button', { name: 'Actions : Réparer une chaise en dix minutes', exact: true }).click();
	await page.getByRole('menuitem', { name: entree, exact: true }).click();
};
const ECRANS: { nom: string; adresse: string; titre: string; puis?: (page: Page) => Promise<unknown> }[] = [
	{ nom: 'idees', adresse: 'idees', titre: 'Idées' },
	{ nom: 'accroches', adresse: 'idees?genre=accroche', titre: 'Idées' },
	{ nom: 'idee-feuille', adresse: 'idees', titre: 'Idées', puis: (page) => ouvrirActions(page, 'Modifier') },
	{ nom: 'idee-video', adresse: 'idees', titre: 'Idées', puis: (page) => ouvrirActions(page, 'En faire une vidéo') },
	{ nom: 'chiffres', adresse: 'chiffres', titre: 'Chiffres' },
	{ nom: 'chiffres-point', adresse: 'chiffres', titre: 'Chiffres', puis: async (page) => { await page.getByRole('group', { name: /^Vues par sortie/ }).focus(); await page.keyboard.press('End'); } },
	{ nom: 'chiffres-vides', adresse: 'chiffres?reseau=youtube', titre: 'Chiffres' },
	{ nom: 'releves', adresse: 'video/v3?onglet=sorties', titre: 'Ranger son atelier', puis: async (page) => { await page.locator('[data-reseau="tiktok"]').getByRole('button', { name: 'Tous les relevés' }).click(); await page.locator('[data-reseau="tiktok"] ul').scrollIntoViewIfNeeded(); } },
	{ nom: 'releve-feuille', adresse: 'video/v3?onglet=sorties', titre: 'Ranger son atelier', puis: (page) => bouton(page, 'Noter les chiffres : TikTok').click() },
];

for (const { nom, adresse, titre, puis } of ECRANS) {
	for (const largeur of [1280, 640]) {
		test(`${nom} à ${largeur} px`, async ({ page }) => {
			const erreurs = suivreErreurs(page);
			await page.setViewportSize({ width: largeur, height: 800 });
			await banc(page, { adresse, releves: RELEVES });
			await expect(page.getByRole('heading', { name: titre, exact: true }).first()).toBeVisible();
			await puis?.(page);
			await page.waitForLoadState('networkidle').catch(() => undefined);
			await capture(page, `${nom}-${largeur}`);
			await sansFauteGrave(page);
			expect(erreurs).toEqual([]);
		});
	}
}
