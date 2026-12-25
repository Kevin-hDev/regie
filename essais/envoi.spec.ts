// L'envoi au téléphone, au banc joué : la feuille, ses trois chemins, le temps qui reste.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { EnvoiVu } from '../ecrans/plateforme/contrat/EnvoiVu.ts';
import { REFUS } from './motsDuMoteur.ts';
import { examiner, envoiVu, transformation } from './outilsDonnees.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc, bouton, detail } from './videoDonnees.ts';

/** Un code de 25 carrés de côté, assez grand pour se voir. */
const CODE = Array.from({ length: 25 }, (_, y) => Array.from({ length: 25 }, (_, x) => ((x * 7 + y * 3 + x * y) % 5 < 2 ? '1' : '0')).join(''));
const feuille = (page: Page) => page.getByRole('dialog', { name: 'Envoi au téléphone' });
const code = (page: Page) => feuille(page).getByRole('img', { name: 'Code à scanner pour ouvrir la page sur ton téléphone' });
const envois = (demandes: Action[]) => demandes.filter(({ type }) => type === 'ouvrir_envoi');

/** Le banc garde le lien ouvert, comme le moteur : `envoi` le rend tant qu'il n'est pas fermé. */
async function ouvrir(page: Page, suite: Partial<EnvoiVu> = {}, refus: Parameters<typeof banc>[2] = {}) {
	const etat: { vu: EnvoiVu | null } = { vu: null };
	const video = detail('vertical');
	video.fiche.pieces.couverture = { chemin: 'affiche.jpg', repere: { octets: 1, bouts: 'x' }, choisi: false };
	const joue = await banc(page, {
		video,
		envoi: () => etat.vu,
		ouvrir_envoi: () => (etat.vu = envoiVu({ code: CODE, fichiers: ['vertical.webm', 'affiche.jpg'], legende: true, ...suite })),
		fermer_envoi: () => { etat.vu = null; return { action: 'a' }; },
		examiner_fichier: examiner, examiner_depot: [],
		transformations: [transformation('t4', { type: 'fini', adresse: null }, { ouvrage: { nom: 'plan large (léger).mp4', genre: 'video', octets: 11_800_000, rangement: 'a_cote' } })],
	}, refus);
	await page.goto('/#/video/v1');
	return { ...joue, etat };
}

test('depuis la vidéo : la version, la couverture et la légende ; le code dit les carrés du moteur', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await ouvrir(page);
	await bouton(page, 'Envoyer au téléphone').click();
	await expect(code(page)).toBeVisible();
	await expect.poll(() => envois(joue.demandes)).toEqual([{ type: 'ouvrir_envoi', fichiers: [{ type: 'video', video: 'v1', chemin: 'vertical.webm' }, { type: 'video', video: 'v1', chemin: 'affiche.jpg' }], legende_de: 'v1' }]);
	await expect(feuille(page)).toContainText('http://192.168.1.20:52345/e/abcdef');
	await expect(feuille(page)).toContainText('La légende');
	await expect(feuille(page)).toContainText('Se ferme dans 9 min');
	await expect(feuille(page)).toContainText("Ton téléphone doit être sur le même Wi-Fi. Quelqu'un");
	const boite = (await code(page).boundingBox())!;
	expect(boite.width).toBeGreaterThanOrEqual(240);
	expect(boite.height).toBeCloseTo(boite.width, 0);
	// Les carrés dessinés, relus un à un : ceux du moteur, avec quatre carrés de marge.
	const dessines = await code(page).evaluate((svg) => {
		const chemin = svg.querySelector('path')!.getAttribute('d')!;
		const noirs = new Set([...chemin.matchAll(/M(\d+) (\d+)h1/g)].map(([, x, y]) => `${x},${y}`));
		const cote = (svg as SVGSVGElement).viewBox.baseVal.width - 8;
		return Array.from({ length: cote }, (_, y) => Array.from({ length: cote }, (_, x) => (noirs.has(`${x + 4},${y + 4}`) ? '1' : '0')).join(''));
	});
	expect(dessines).toEqual(CODE);
	await capture(page, 'envoi-ouvert');
	await sansFauteGrave(page);
	await bouton(page, "Copier l'adresse").focus();
	await feuille(page).getByRole('button', { name: 'Mon téléphone ne trouve pas la page' }).click();
	await expect(feuille(page)).toContainText('Un VPN aussi.');
	// Le code ne recouvre pas l'adresse, même quand la feuille déborde.
	const dessus = (await code(page).boundingBox())!;
	const dessous = (await bouton(page, "Copier l'adresse").boundingBox())!;
	expect(dessous.y).toBeGreaterThanOrEqual(dessus.y + dessus.height);
	await capture(page, 'envoi-depannage');
	const garde = await page.evaluate(() => [location.href, JSON.stringify(sessionStorage), JSON.stringify(localStorage)].join(' '));
	expect(garde).not.toContain('52345');
	expect(erreurs).toEqual([]);
});

test('fermer la feuille laisse le lien dans les travaux ; il se rouvre, puis se ferme', async ({ page }) => {
	const joue = await ouvrir(page, { ouvert: true });
	const envoyer = bouton(page, 'Envoyer au téléphone');
	await envoyer.focus();
	await page.keyboard.press('Enter');
	await expect(feuille(page)).toContainText('Ton téléphone a ouvert la page.');
	await page.keyboard.press('Escape');
	await expect(feuille(page)).toHaveCount(0);
	await expect(envoyer).toBeFocused();
	expect(joue.demandes.filter(({ type }) => type === 'fermer_envoi')).toEqual([]);
	await joue.annoncer({ type: 'travail', travail: { id: 'e1', genre: 'envoi', video: null, etat: { type: 'en_cours', part: 0 } } });
	const travail = page.getByRole('button', { name: 'Envoi au téléphone', exact: true });
	await capture(page, 'envoi-travaux');
	await travail.click();
	await expect(code(page)).toBeVisible();
	expect(envois(joue.demandes)).toHaveLength(1);
	await feuille(page).getByRole('button', { name: 'Fermer le lien' }).click();
	await expect(feuille(page)).toContainText('Le lien est fermé.');
	await capture(page, 'envoi-ferme');
	await sansFauteGrave(page);
	await feuille(page).getByRole('button', { name: 'Recommencer' }).click();
	await expect(code(page)).toBeVisible();
	expect(envois(joue.demandes)).toHaveLength(2);
});

test('la dernière minute se compte à la seconde, puis le lien est fermé ; un second envoi remplace', async ({ page }) => {
	await ouvrir(page, { ferme_le: new Date(Date.now() + 8000).toISOString() });
	await bouton(page, 'Envoyer au téléphone').click();
	await expect(feuille(page)).toContainText(/Se ferme dans\s[1-8]\ss/);
	await expect(feuille(page)).toContainText('Le lien est fermé.', { timeout: 15_000 });
	await page.keyboard.press('Escape');
	await bouton(page, 'Envoyer au téléphone').click();
	await expect(feuille(page)).toContainText('Ce lien remplace le précédent.');
});

test('depuis le volet Fichiers, un seul fichier ; depuis la boîte à outils, le fichier fabriqué', async ({ page }) => {
	const joue = await ouvrir(page);
	await page.goto('/#/video/v1?onglet=fichiers');
	await bouton(page, 'Actions sur notes.md').click();
	await expect(page.getByRole('menuitem', { name: 'Ouvrir dans la boîte à outils' })).toHaveCount(0);
	await page.getByRole('menuitem', { name: 'Envoyer au téléphone' }).click();
	await expect.poll(() => envois(joue.demandes).at(-1)).toEqual({ type: 'ouvrir_envoi', fichiers: [{ type: 'video', video: 'v1', chemin: 'notes.md' }], legende_de: null });
	await page.keyboard.press('Escape');
	await expect(bouton(page, 'Actions sur notes.md')).toBeFocused();
	await bouton(page, 'Actions sur brouillon.webm').click();
	await page.getByRole('menuitem', { name: 'Ouvrir dans la boîte à outils' }).click();
	await expect(page).toHaveURL(/#\/outils$/);
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(1);
	await bouton(page, 'Actions sur plan large (léger).mp4').click();
	await page.getByRole('menuitem', { name: 'Envoyer au téléphone' }).click();
	await expect.poll(() => envois(joue.demandes).at(-1)).toEqual({ type: 'ouvrir_envoi', fichiers: [{ type: 'ouvrage', travail: 't4' }], legende_de: null });
});

test('un refus du moteur se dit avec de quoi recommencer ; la largeur étroite', async ({ page }) => {
	const phrase = REFUS.sansReseau.message;
	await ouvrir(page, {}, { ouvrir_envoi: REFUS.sansReseau });
	await bouton(page, 'Envoyer au téléphone').click();
	await expect(feuille(page)).toContainText(phrase);
	await expect(feuille(page).getByRole('button', { name: 'Recommencer' })).toBeVisible();
	await capture(page, 'envoi-refus');
	await sansFauteGrave(page);
	await page.unrouteAll({ behavior: 'wait' });
	await ouvrir(page);
	await page.reload();
	await page.setViewportSize({ width: 390, height: 800 });
	await bouton(page, 'Envoyer au téléphone').click();
	await expect(code(page)).toBeVisible();
	await capture(page, 'envoi-etroit');
	await sansFauteGrave(page);
	const [large, boite] = [(await code(page).boundingBox())!, (await feuille(page).boundingBox())!];
	expect(large.width).toBeGreaterThanOrEqual(240);
	expect((await bouton(page, "Copier l'adresse").boundingBox())!.y).toBeGreaterThanOrEqual(large.y + large.height);
	expect(large.x + large.width).toBeLessThanOrEqual(boite.x + boite.width);
});

test('au clavier seul : envoyer, copier, fermer le lien', async ({ page, context }) => {
	await context.grantPermissions(['clipboard-read', 'clipboard-write']);
	const joue = await ouvrir(page);
	// La barre du haut précède le lecteur : on y remonte.
	const envoyer = bouton(page, 'Envoyer au téléphone');
	await bouton(page, 'Revenir au début').focus();
	for (let essai = 0; essai < 8 && !(await envoyer.evaluate((element) => element === document.activeElement)); essai += 1) await page.keyboard.press('Shift+Tab');
	await expect(envoyer).toBeFocused();
	await page.keyboard.press('Enter');
	await expect(code(page)).toBeVisible();
	await auClavier(page, "Copier l'adresse");
	await expect.poll(() => page.evaluate(() => navigator.clipboard.readText())).toBe('http://192.168.1.20:52345/e/abcdef');
	await auClavier(page, 'Fermer le lien');
	await expect(feuille(page)).toContainText('Le lien est fermé.');
	expect(joue.demandes.filter(({ type }) => type === 'fermer_envoi')).toHaveLength(1);
});

test("le Wi-Fi de l'ordinateur se coupe : le code s'efface, dit pourquoi, et revient avec lui", async ({ page }) => {
	const joue = await ouvrir(page);
	await bouton(page, 'Envoyer au téléphone').click();
	await expect(code(page)).toBeVisible();
	const devenir = async (joignable: boolean) => { joue.etat.vu = { ...joue.etat.vu!, joignable }; await joue.annoncer({ type: 'envoi' }); };
	await devenir(false);
	await expect(feuille(page)).toContainText("L'ordinateur a perdu ce Wi-Fi");
	await expect(code(page)).toHaveCount(0);
	await expect(feuille(page)).not.toContainText('52345');
	await capture(page, 'envoi-wifi-perdu');
	await sansFauteGrave(page);
	await devenir(true);
	await expect(code(page)).toBeVisible();
	await devenir(false);
	await feuille(page).getByRole('button', { name: 'Recommencer' }).click();
	await expect(code(page)).toBeVisible();
	expect(envois(joue.demandes)).toHaveLength(2);
});
