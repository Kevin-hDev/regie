// Les images arrêtées sur les vraies commandes : la marque tombe où l'image s'arrête, « C'est voulu » tient, et l'erreur notée se retrouve ailleurs.
import { expect, type Page } from '@playwright/test';
import { controler, creerCompte, dossier, ilManque, regler, repond, rouvrir, PRETE } from './gestesControle.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { lecture } from './videoDonnees.ts';
import { test } from './vraiBanc.ts';

/** Comme `figee.mp4` est fabriquée, à 15 images par seconde. */
const FIGE = { debut_s: 32 / 15, fin_s: 63 / 15 };
const DUREE_S = 6;
const NOM = /^Image arrêtée 2,1\ss, de 0:02,1 à 0:04,2$/;
const marque = (page: Page) => page.locator('.regle').getByRole('button', { name: /^Image arrêtée/ });
const voulu = (page: Page) => page.getByRole('menuitemcheckbox', { name: "C'est voulu" });

test.setTimeout(90_000);

test('deux secondes figées ont leur marque au bon endroit ; « C’est voulu » tient, « Ne plus refaire » retrouve le défaut ailleurs', async ({ page, reel }) => {
	const erreurs = suivreErreurs(page);
	dossier(reel, 'Pain', 'figee.mp4');
	dossier(reel, 'Soupe', 'figee.mp4');
	dossier(reel, 'Tarte', 'saine.mp4');
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	const tarte = await regler(page, reel, 'Tarte');
	await repond(page, PRETE);
	await expect(marque(page)).toHaveCount(0);
	const soupe = await regler(page, reel, 'Soupe');
	await repond(page, PRETE);
	const pain = await regler(page, reel, 'Pain');
	await repond(page, PRETE);

	await expect(marque(page)).toHaveCount(1);
	await expect(marque(page)).toHaveAccessibleName(NOM);
	const [regle, boite] = await Promise.all([page.locator('.regle .figes').boundingBox(), marque(page).boundingBox()]);
	expect((boite!.x - regle!.x) / regle!.width).toBeCloseTo(FIGE.debut_s / DUREE_S, 1);
	expect(boite!.width / regle!.width).toBeCloseTo((FIGE.fin_s - FIGE.debut_s) / DUREE_S, 1);
	await capture(page, 'reel-figes');
	await marque(page).click();
	await expect.poll(async () => (await lecture(page)).instant).toBeCloseTo(FIGE.debut_s, 1);
	await sansFauteGrave(page);
	await voulu(page).click();
	await expect(voulu(page)).toBeChecked();

	await rouvrir(page, reel, pain);
	await repond(page, PRETE);
	await marque(page).click();
	await expect(voulu(page)).toBeChecked();

	// Notée depuis celle-ci, où elle est voulue, l'erreur ne compte que dans l'autre.
	await page.getByRole('menuitem', { name: 'Ne plus refaire' }).click();
	const feuille = page.getByRole('dialog', { name: 'Ne plus refaire' });
	await expect(feuille).toContainText('Exemple : « Pain », à 0:02');
	await feuille.getByRole('button', { name: 'Noter' }).click();
	await expect(feuille).toHaveCount(0);
	await repond(page, PRETE);
	await controler(page, reel, soupe);
	await ilManque(page, ['Images arrêtées', 'de 0:02,1 à 0:04,2']);
	await capture(page, 'reel-figes-revenue');
	await controler(page, reel, tarte);
	await repond(page, PRETE);
	expect(erreurs).toEqual([]);
});
