// Les transitions, la vitesse, le mouvement et les couleurs : ce qui se voit, et ce qui part au moteur.
import type { Plan } from '../ecrans/plateforme/contrat/Plan.ts';
import { auTrait, montagePlein, ouvrirPlein, plan, pose } from './montagePlein.ts';
import { expect, test, type Page } from './page.ts';
import { capture, sansFauteGrave, suivreErreurs, auClavier } from './regard.ts';

const rail = (page: Page, nom: string) => page.locator('.rail-ajouts').getByRole('button', { name: nom });
const marques = (page: Page) => page.locator('.jointure');
const volet = (page: Page) => page.locator('.volet-reglages');
const passage = (page: Page, nom: string) => page.getByRole('button', { name: nom, exact: true });
const posees = ({ etat }: { etat: { vu: { montage: { plans: Plan[] } } } }) => etat.vu.montage.plans.map(({ id, transition }) => (transition ? `${id} ${transition.sorte} ${transition.duree_s}` : id));

test('un clic pose la transition sur la coupe la plus proche du trait, la marque se choisit et se règle', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page);
	await rail(page, 'Transitions').click();
	await auTrait(page, 9.5);
	await passage(page, 'Fondu').click();
	await expect.poll(() => posees(vivant)).toEqual(['a', 'b fondu 0.4', 'c', 'd', 'e', 'f']);
	expect(vivant.gestes[0]).toMatchObject({ geste: 'transition' });
	await expect(marques(page)).toHaveCount(1);
	await expect(marques(page)).toHaveAttribute('aria-pressed', 'true');
	await expect(volet(page)).toContainText('Transition');
	await capture(page, 'c2-transitions');
	await sansFauteGrave(page);
	await volet(page).getByRole('button', { name: /Sorte/ }).click();
	await page.getByRole('menuitemradio', { name: 'Cercle' }).click();
	await expect.poll(() => posees(vivant)[1]).toBe('b cercle 0.4');
	await volet(page).getByRole('button', { name: 'Mettre partout' }).click();
	await expect.poll(() => posees(vivant)).toEqual(['a cercle 0.4', 'b cercle 0.4', 'c cercle 0.4', 'd cercle 0.4', 'e cercle 0.4', 'f']);
	await expect(marques(page)).toHaveCount(5);
	await volet(page).getByRole('button', { name: 'Retirer' }).click();
	await expect.poll(() => posees(vivant)[1]).toBe('b');
	await expect(marques(page)).toHaveCount(4);
	expect(erreurs).toEqual([]);
});

test('au clavier : poser, choisir la marque, allonger la durée, la supprimer', async ({ page }) => {
	const vivant = await ouvrirPlein(page, montagePlein({ plans: [plan('a', 'semis', 4), plan('b', 'arrosage', 0.5)] }));
	// La première ouverture dépasse parfois les 5 s d'attente sur une machine chargée.
	await expect(page.locator('.rail-ajouts')).toBeVisible({ timeout: 60_000 });
	await auClavier(page, 'Transitions');
	await passage(page, 'Zoom').focus();
	await page.keyboard.press('Enter');
	await expect.poll(() => posees(vivant)).toEqual(['a zoom 0.4', 'b']);
	await marques(page).focus();
	await page.keyboard.press('Enter');
	const duree = volet(page).getByRole('slider', { name: 'Durée' });
	await duree.focus();
	for (let pas = 0; pas < 4; pas += 1) await page.keyboard.press('ArrowRight');
	await expect.poll(() => posees(vivant)[0]).toBe('a zoom 0.8');
	await expect(volet(page)).toContainText('Dure 0,5 s : le plan suivant est plus court');
	await marques(page).focus();
	await page.keyboard.press('Delete');
	await expect.poll(() => posees(vivant)[0]).toBe('a');
});

test('avec un seul plan, le volet dit pourquoi rien ne se pose', async ({ page }) => {
	await ouvrirPlein(page, montagePlein({ plans: [plan('a', 'semis', 4)] }));
	await rail(page, 'Transitions').click();
	await expect(page.getByText('Une transition va entre deux plans')).toBeVisible();
	await expect(passage(page, 'Fondu')).toBeDisabled();
});

test('le volet range les transitions par famille, les cherche, et anime celle qu’on survole au clavier', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	await ouvrirPlein(page);
	await rail(page, 'Transitions').click();
	await expect(page.getByRole('heading', { name: 'Caméra' })).toBeVisible();
	const toile = passage(page, 'Filé à gauche').locator('canvas');
	const image = () => toile.evaluate((un) => (un as HTMLCanvasElement).toDataURL());
	// Les vignettes se peignent une à une.
	await expect.poll(async () => (await image()).length, { timeout: 20_000 }).toBeGreaterThan(3000);
	const repos = await image();
	await passage(page, 'Filé à gauche').focus();
	await expect.poll(image).not.toBe(repos);
	await passage(page, 'Fondu').focus();
	await expect.poll(image).toBe(repos);
	await page.emulateMedia({ reducedMotion: 'reduce' });
	await passage(page, 'Filé à gauche').focus();
	await page.waitForTimeout(300);
	expect(await image()).toBe(repos);
	await capture(page, `c1-volet-${process.env.REGIE_THEME ?? 'dark'}`);
	await sansFauteGrave(page);
	await page.getByRole('textbox', { name: 'Rechercher une transition' }).fill('coeur');
	await expect(page.locator('.passage')).toHaveText(['Cœur']);
	await page.getByRole('textbox', { name: 'Rechercher une transition' }).fill('zzz');
	await expect(page.getByText('Aucune transition de ce nom.')).toBeVisible();
	expect(erreurs).toEqual([]);
});

test('les trois faces d’un plan : la vitesse garde le passage, le mouvement et les couleurs partent au moteur', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const vivant = await ouvrirPlein(page);
	const c = () => vivant.etat.vu.montage.plans[2];
	await pose(page, 'c').click();
	await capture(page, 'c2-plan-image');
	await sansFauteGrave(page);
	await volet(page).getByRole('tab', { name: 'Vitesse' }).click();
	await volet(page).getByRole('radio', { name: '× 2,00' }).click();
	await expect.poll(() => [c().vitesse, c().duree_s]).toEqual([2, 3]);
	expect(vivant.gestes.at(-1)).toMatchObject({ geste: 'vitesse' });
	await volet(page).getByRole('switch', { name: 'Garder la hauteur de la voix' }).click();
	await expect.poll(() => c().garder_hauteur).toBe(false);
	await capture(page, 'c2-plan-vitesse');
	await sansFauteGrave(page);
	await volet(page).getByRole('tab', { name: 'Image' }).click();
	await volet(page).getByRole('radio', { name: 'Arrière' }).click();
	await expect.poll(() => c().mouvement).toEqual({ de: 1.15, a: 1 });
	const lumiere = volet(page).getByRole('slider', { name: 'Lumière' });
	await lumiere.focus();
	await page.keyboard.press('ArrowRight');
	await expect.poll(() => c().couleurs.lumiere).toBe(0.01);
	await lumiere.scrollIntoViewIfNeeded();
	await capture(page, 'c2-plan-couleurs');
	await volet(page).getByRole('button', { name: 'Remettre à zéro' }).click();
	await expect.poll(() => c().couleurs.lumiere).toBe(0);
	await pose(page, 'd').click();
	await volet(page).getByRole('tab', { name: 'Vitesse' }).click();
	await expect(volet(page)).toContainText("Une photo n'a pas de vitesse.");
	await volet(page).getByRole('tab', { name: 'Son' }).click();
	await capture(page, 'c2-plan-son');
	expect(erreurs).toEqual([]);
});
