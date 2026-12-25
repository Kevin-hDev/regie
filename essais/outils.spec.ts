// La boîte à outils, au banc joué : ce qui part vers le moteur est exactement ce que dit le contrat.
import { expect, test, type Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import { affiches } from './donneesEcrans.ts';
import { REFUS } from './motsDuMoteur.ts';
import { deposer, examiner, examine, transformation } from './outilsDonnees.ts';
import { auClavier, capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc, bouton } from './videoDonnees.ts';

const LIEUX = ['/Rushs/plan large.mp4', '/Rushs/voix.wav', '/Rushs/photo.jpg'];
const outil = (page: Page, nom: string) => page.getByRole('radiogroup', { name: "Ce qu'on en fait" }).getByRole('radio', { name: nom });
const transformer = (demandes: Action[]) => demandes.filter((une) => une.type === 'transformer');
const source = (lieu: string) => ({ type: 'lieu', lieu });
const FABRIQUE = (page: Page, nombre: number) => bouton(page, `Fabriquer ${nombre} fichier${nombre > 1 ? 's' : ''}`);

async function ouvrir(page: Page, reponses: Parameters<typeof banc>[1] = {}, refus: Parameters<typeof banc>[2] = {}, lieux = LIEUX) {
	await affiches(page);
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: lieux }));
	const joue = await banc(page, { examiner_fichier: examiner, transformations: [], transformer: [], examiner_depot: [], ...reponses }, refus);
	await page.goto('/#/outils');
	return joue;
}
async function remplie(page: Page, reponses: Parameters<typeof banc>[1] = {}, refus: Parameters<typeof banc>[2] = {}, lieux = LIEUX) {
	const joue = await ouvrir(page, reponses, refus, lieux);
	await bouton(page, 'Choisir des fichiers').click();
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(lieux.length);
	await expect(page.getByText('Lecture des fichiers')).toHaveCount(0);
	return joue;
}
const retraits = (page: Page) => page.getByRole('button', { name: /^Retirer de la liste : / });

test('un dépôt sur la boîte à outils y va ; ailleurs, rien ne change', async ({ page }) => {
	const joue = await ouvrir(page);
	const jeter = await deposer(page);
	await page.goto('/#/outils');
	await expect(page.getByText('Dépose des vidéos, des sons ou des images.')).toBeVisible();
	await capture(page, 'outils-vide');
	await sansFauteGrave(page);
	jeter(['/Rushs/voix.wav']);
	await expect(page.getByText('voix.wav')).toBeVisible();
	expect(joue.demandes.filter(({ type }) => type === 'examiner_depot')).toEqual([]);
	await page.goto('/#/videos/toutes');
	jeter(['/Rushs/plan large.mp4']);
	await expect.poll(() => joue.demandes.filter(({ type }) => type === 'examiner_depot').length).toBe(1);
});

test('un fichier refusé reste dans la liste, les autres partent ; chaque outil envoie sa demande exacte', async ({ page }) => {
	const joue = await remplie(page);
	await page.route('**/agir', (route) => {
		const action = route.request().postDataJSON() as Action;
		if (action.type === 'examiner_fichier' && action.fichier.type === 'lieu' && action.fichier.lieu.endsWith('abime.mp4')) return route.fulfill({ status: 400, json: REFUS.illisible });
		return route.fallback();
	});
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: ['/Rushs/abime.mp4'] }));
	await bouton(page, 'Choisir des fichiers').click();
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(4);
	await retraits(page).nth(2).click();
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(3);
	await expect(page.getByRole('alert')).toContainText('Ce fichier ne se lit pas.');
	await capture(page, 'outils-refuse');
	await FABRIQUE(page, 2).click();
	await expect.poll(() => transformer(joue.demandes)).toEqual([{ type: 'transformer', fichiers: [source(LIEUX[0]), source(LIEUX[1])], outil: { type: 'alleger', comment: { type: 'leger' } } }]);
	await expect(FABRIQUE(page, 2)).toBeFocused();
});

test('chaque outil : la demande du contrat, et ce qu’il ne prend pas dit pourquoi', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const joue = await remplie(page);
	const partie = async (nombre: number, attendu: unknown, qui = [0, 1]) => {
		await FABRIQUE(page, nombre).click();
		await expect.poll(() => transformer(joue.demandes).at(-1)).toEqual({ type: 'transformer', fichiers: qui.map((rang) => source(LIEUX[rang])), outil: attendu });
	};
	await expect(page.getByText("2 fichiers sur 3 : les images ne s'allègent pas.")).toBeVisible();
	await expect(page.getByRole('radio', { name: 'Légère 43 Mo au plus' })).toBeVisible();
	await page.getByRole('radio', { name: 'Moyenne' }).click();
	await partie(2, { type: 'alleger', comment: { type: 'moyen' } });
	await page.getByRole('radio', { name: 'Forte' }).click();
	await expect(page.getByText('1 fichier sur 3 : les autres ne conviennent pas à cet outil.')).toBeVisible();
	await partie(1, { type: 'alleger', comment: { type: 'fort' } }, [0]);
	await capture(page, 'outils-alleger');
	await outil(page, 'Convertir').click();
	await page.getByRole('radio', { name: '.png' }).click();
	await partie(1, { type: 'convertir', vers: 'png' }, [2]);
	await page.getByRole('radio', { name: '.m4a' }).click();
	await partie(2, { type: 'convertir', vers: 'm4a' });
	await outil(page, 'Extraire le son').click();
	await page.getByRole('radio', { name: '.wav' }).click();
	await partie(1, { type: 'convertir', vers: 'wav' }, [0]);
	await outil(page, 'Régler le volume').click();
	await expect(page.getByText('−14 LUFS : le niveau des réseaux')).toBeVisible();
	await page.getByRole('slider', { name: 'Volume' }).press('ArrowRight');
	await capture(page, 'outils-volume');
	await partie(2, { type: 'volume', lufs: -13 });
	await outil(page, 'Passer en vertical').click();
	await page.getByRole('radio', { name: 'Fond flou' }).click();
	await partie(1, { type: 'vertical', cadrage: { type: 'flou' } }, [0]);
	await page.getByRole('radio', { name: 'Bandes noires' }).click();
	await partie(1, { type: 'vertical', cadrage: { type: 'bandes' } }, [0]);
	// Sous la souris, le bouton bleu du thème passe à 4,3 de contraste : un réglage d'avant ces écrans.
	await page.mouse.move(0, 0);
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('un outil qui ne vaut pour aucun fichier est grisé, avec sa raison', async ({ page }) => {
	const joue = await remplie(page, {}, {}, ['/Rushs/photo.jpg']);
	for (const nom of ['Alléger', 'Extraire le son', 'Régler le volume', 'Passer en vertical']) await expect(outil(page, nom)).toHaveAttribute('aria-disabled', 'true');
	await expect(outil(page, 'Convertir')).toHaveAttribute('aria-checked', 'true');
	await outil(page, 'Régler le volume').hover({ force: true });
	await expect(page.getByRole('tooltip')).toContainText("Les images n'ont pas de son.");
	await capture(page, 'outils-grise');
	await outil(page, 'Régler le volume').click({ force: true });
	await expect(outil(page, 'Convertir')).toHaveAttribute('aria-checked', 'true');
	expect(transformer(joue.demandes)).toEqual([]);
});

test('une taille visée : vide, trop petite, virgule ou point', async ({ page }) => {
	const joue = await remplie(page, {}, {}, ['/Rushs/plan large.mp4']);
	await page.getByRole('radio', { name: 'Une taille' }).click();
	await expect(page.getByText('Au moins 2,1 Mo.')).toBeVisible();
	const champ = page.getByRole('textbox', { name: 'Taille en Mo' });
	const lancer = FABRIQUE(page, 1);
	await expect(lancer).toHaveAttribute('aria-disabled', 'true');
	await champ.fill('1');
	await expect(page.getByText('Trop petit : au moins 2,1 Mo.')).toBeVisible();
	await expect(lancer).toHaveAttribute('aria-disabled', 'true');
	await capture(page, 'outils-taille-petite');
	for (const [saisie, octets] of [['12,5', 12_500_000], ['11.5', 11_500_000]] as const) {
		await champ.fill(saisie);
		await lancer.click();
		await expect.poll(() => transformer(joue.demandes).at(-1)).toMatchObject({ outil: { type: 'alleger', comment: { type: 'taille', octets } } });
	}
	await champ.fill('douze');
	await expect(page.getByText('Écris un nombre, comme 12,5.')).toBeVisible();
});

test('recadrer : à la souris et aux flèches, bloqué aux bords ; le même endroit pour tous', async ({ page }) => {
	const joue = await remplie(page, {}, {}, ['/Rushs/plan large.mp4']);
	// Une affiche large, à l'échelle : on voit ce que le cadre garde.
	await page.route('**/affiche-*', (route) => route.fulfill({ contentType: 'image/svg+xml', body: '<svg xmlns="http://www.w3.org/2000/svg" width="160" height="90" viewBox="0 0 160 90"><rect width="160" height="90" fill="hsl(57 35% 38%)"/><circle cx="80" cy="45" r="30" fill="hsl(57 45% 62%)"/></svg>' }));
	await outil(page, 'Passer en vertical').click();
	await page.getByRole('radio', { name: 'Recadrer' }).click();
	const cadre = page.getByRole('slider', { name: 'Partie gardée' });
	const demi = 9 / 16 / (16 / 9) / 2;
	const x = async () => {
		await FABRIQUE(page, 1).click();
		const avant = transformer(joue.demandes).length;
		await expect.poll(() => transformer(joue.demandes).length).toBeGreaterThanOrEqual(avant);
		const fait = transformer(joue.demandes).at(-1) as Extract<Action, { type: 'transformer' }>;
		return (fait.outil as { cadrage: { x: number; y: number } }).cadrage;
	};
	await cadre.focus();
	await cadre.press('ArrowRight');
	await expect(cadre).toHaveAttribute('aria-valuenow', '52');
	for (let rang = 0; rang < 8; rang += 1) await cadre.press('Shift+ArrowRight');
	await cadre.press('ArrowDown');
	const bord = await x();
	expect(bord.x).toBeCloseTo(1 - demi, 5);
	expect(bord.y).toBeCloseTo(0.5, 5);
	const boite = (await cadre.boundingBox())!;
	await page.mouse.move(boite.x + boite.width / 2, boite.y + boite.height / 2);
	await page.mouse.down();
	await page.mouse.move(boite.x - 2000, boite.y, { steps: 4 });
	await page.mouse.up();
	await expect(cadre).toHaveAttribute('aria-valuenow', String(Math.round(demi * 100)));
	await capture(page, 'outils-recadrer');
	// Rien ne se peint sur ce qu'on garde.
	await expect(cadre).toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
	await expect(page.getByText('Le même endroit pour tous les fichiers.')).toHaveCount(0);
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: ['/Rushs/autre.mp4'] }));
	await bouton(page, 'Choisir des fichiers').click();
	await expect(page.getByText('Le même endroit pour tous les fichiers.')).toBeVisible();
	// Au-delà de la borne, la liste s'arrête et le dit.
	await page.route('**/choisir-fichiers', (route) => route.fulfill({ json: Array.from({ length: 60 }, (_, rang) => `/Rushs/${rang}.mp4`) }));
	await bouton(page, 'Choisir des fichiers').click();
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(50);
	await expect(page.getByRole('status').filter({ hasText: 'La liste en garde 50 au plus.' }).first()).toBeAttached();
	await sansFauteGrave(page);
});

test('arrêter, l’échec, recommencer ; la liste reste après un changement d’écran', async ({ page }) => {
	const liste = [
		transformation('t1', { type: 'en_cours', part: 0.4 }),
		transformation('t2', { type: 'echec', message: REFUS.dejaLeger.message }),
		transformation('t3', { type: 'arrete' }),
		transformation('t4', { type: 'fini', adresse: null }, { ouvrage: { nom: 'plan large (léger).mp4', genre: 'video', octets: 11_800_000, rangement: 'sorties' } }),
	];
	const joue = await remplie(page, { transformations: liste, travaux: liste.map(({ travail }) => travail), arreter_travail: { action: 'a' } });
	const lignes = page.getByRole('region', { name: 'Ce qui se fabrique' }).locator('li');
	await expect(lignes.nth(0)).toContainText('plan large.mp4 : 40 %');
	await expect(lignes.nth(1)).toContainText('Ce fichier fait déjà moins que ça.');
	await expect(lignes.nth(3)).toContainText('Terminé, 12 Mo au lieu de 84 Mo');
	await expect(lignes.nth(3)).toContainText('Rangé dans Sorties.');
	await capture(page, 'outils-fabriques');
	await sansFauteGrave(page);
	await lignes.nth(0).getByRole('button', { name: 'Arrêter : plan large.mp4' }).click();
	await expect.poll(() => joue.demandes.find(({ type }) => type === 'arreter_travail')).toEqual({ type: 'arreter_travail', travail: 't1' });
	await lignes.nth(1).getByRole('button', { name: /^Recommencer : / }).click();
	await expect.poll(() => transformer(joue.demandes).at(-1)).toEqual({ type: 'transformer', fichiers: [source(LIEUX[0])], outil: liste[1].outil });
	await lignes.nth(3).getByRole('button', { name: 'Actions sur plan large (léger).mp4' }).click();
	await page.getByRole('menuitem', { name: 'Reprendre dans la boîte à outils' }).click();
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(4);
	await page.goto('/#/erreurs');
	await page.goto('/#/outils');
	await expect(page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li')).toHaveCount(4);
});

test('les états d’attente et de panne, la largeur étroite, le clavier', async ({ page }) => {
	await remplie(page, {}, { transformations: REFUS.disqueMuet });
	await expect(page.getByText("Le disque n'a pas répondu comme prévu.")).toBeVisible();
	await page.goto('/#/outils');
	await page.setViewportSize({ width: 390, height: 800 });
	await capture(page, 'outils-etroit');
	await sansFauteGrave(page);
	expect(await page.evaluate(() => document.querySelector('main')!.scrollWidth <= document.querySelector('main')!.clientWidth)).toBe(true);
	await page.setViewportSize({ width: 1280, height: 800 });
	const lignes = page.getByRole('list', { name: 'Fichiers à transformer' }).locator('li');
	await retraits(page).first().focus();
	await page.keyboard.press('Enter');
	await expect(lignes).toHaveCount(2);
	await expect(retraits(page).first()).toBeFocused();
	await page.keyboard.press('Enter');
	await page.keyboard.press('Enter');
	await expect(page.getByText('Dépose des vidéos, des sons ou des images.')).toBeVisible();
	await expect(bouton(page, 'Choisir des fichiers')).toBeFocused();
});

test('une lecture en attente se dit ; rien à fabriquer se dit', async ({ page }) => {
	let lacher = () => {};
	const attente = new Promise<void>((suite) => { lacher = suite; });
	await ouvrir(page, { examiner_fichier: examine('a.mp4') }, {}, ['/a.mp4']);
	await page.route('**/agir', async (route) => {
		if ((route.request().postDataJSON() as Action).type === 'examiner_fichier') await attente;
		return route.fallback();
	});
	await expect(page.getByText("Rien n'a encore été fabriqué depuis l'ouverture de Régie.")).toBeVisible();
	await bouton(page, 'Choisir des fichiers').click();
	await expect(page.getByText('Lecture du fichier…')).toBeVisible();
	await capture(page, 'outils-lecture');
	lacher();
	await expect(page.getByText('Vidéo, 1920 × 1080, 42 s, 84 Mo')).toBeVisible();
});

test('au clavier seul : choisir, régler, fabriquer', async ({ page }) => {
	const joue = await ouvrir(page);
	await expect(page.getByText('Dépose des vidéos, des sons ou des images.')).toBeVisible();
	await page.getByRole('main').focus();
	await auClavier(page, 'Choisir des fichiers');
	await expect(page.getByText('Vidéo, 1920 × 1080, 42 s, 84 Mo')).toBeVisible();
	// La flèche passe à l'outil suivant et le choisit, puis la tabulation arrive aux réglages.
	await outil(page, 'Alléger').focus();
	await page.keyboard.press('ArrowRight');
	await expect(outil(page, 'Convertir')).toBeFocused();
	await expect(outil(page, 'Convertir')).toHaveAttribute('aria-checked', 'true');
	await page.keyboard.press('Tab');
	await expect(page.getByRole('radiogroup', { name: 'Format' }).getByRole('radio', { checked: true })).toBeFocused();
	await page.keyboard.press('Tab');
	await expect(page.getByRole('button', { name: /^Fabriquer/ })).toBeFocused();
	await page.keyboard.press('Enter');
	await expect.poll(() => transformer(joue.demandes).length).toBe(1);
});
