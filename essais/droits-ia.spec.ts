// Ce que l'utilisateur permet à son IA : douze cases dans les Réglages, et l'avis quand elle prépare un envoi. Banc joué.
import { expect, test, type Page } from './page.ts';
import type { DroitIa } from '../ecrans/plateforme/contrat/DroitIa.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import { VUES } from './bancJoue.ts';
import { envoiVu } from './outilsDonnees.ts';
import { capture, sansFauteGrave, suivreErreurs } from './regard.ts';
import { banc } from './videoDonnees.ts';

const PHRASE = "Régie n'a pas pu écrire ce réglage. Libère de la place, puis recommence.";
const REFUS: Erreur = { code: 'disque', message: PHRASE, reessayable: false };
const FERMEE = { ouverte: false, branchement: null, empechee: null, derniere_le: null };
type Changement = { preference: { nom: 'refus_ia'; valeur: DroitIa[] } };

/** Un moteur qui garde les cases, comme le vrai. */
async function ouvrir(page: Page, depart: DroitIa[] = [], refus: { preferences?: Erreur; changer_preference?: Erreur } = {}) {
	const garde = structuredClone(VUES);
	garde.preferences.refus_ia = depart;
	const joue = await banc(page, {
		porte_ia: FERMEE, claude_code: 'absent',
		preferences: () => structuredClone(garde),
		changer_preference: ({ preference }: Changement) => { garde.preferences.refus_ia = preference.valeur; return structuredClone(garde); },
	}, refus);
	await page.goto('/#/reglages/ia');
	const section = page.getByRole('region', { name: 'Ce que tu permets à ton IA' });
	const envois = () => joue.demandes.filter(({ type }) => type === 'changer_preference').map((une) => (une as unknown as Changement).preference.valeur);
	return { ...joue, garde, section, envois, la: (nom: string) => section.getByRole('checkbox', { name: nom, exact: true }) };
}

test('au départ tout est coché, et chaque case dit ce qu’elle couvre', async ({ page }) => {
	const erreurs = suivreErreurs(page);
	const { section, la } = await ouvrir(page);
	await expect(section.getByRole('checkbox')).toHaveCount(12);
	await expect(section.getByRole('checkbox', { checked: true })).toHaveCount(12);
	await expect(la("Vider l'historique et les anciennes versions")).toHaveAccessibleDescription(/Ça ne s'annule pas/);
	await expect(section).toContainText("Une IA qui ouvre elle-même les fichiers de ton ordinateur n'est pas retenue par elles.");
	for (const width of [1280, 900, 640]) {
		await page.setViewportSize({ width, height: 800 });
		expect(await page.locator('main').evaluate((main) => main.scrollWidth > main.clientWidth + 1), `${width}`).toBe(false);
		const haut = await page.locator('main').evaluate((main) => main.scrollHeight);
		await page.setViewportSize({ width, height: Math.min(haut + 80, 3000) });
		expect(new Set(await section.locator('.droits > [role=group]').evaluateAll((groupes) => groupes.map((g) => g.getBoundingClientRect().top))).size, `${width} : les deux titres à la même hauteur`).toBe(1);
		await capture(page, `droits-ia-${width}`);
	}
	await sansFauteGrave(page);
	expect(erreurs).toEqual([]);
});

test('décocher retire ce droit seulement, recocher le rend', async ({ page }) => {
	const { la, envois, section } = await ouvrir(page, ['jeter']);
	await expect(la('Mettre des fichiers à la corbeille')).not.toBeChecked();
	await la("Vider l'historique et les anciennes versions").click();
	await expect(la("Vider l'historique et les anciennes versions")).not.toBeChecked();
	await la('Mettre des fichiers à la corbeille').click();
	await expect(la('Mettre des fichiers à la corbeille')).toBeChecked();
	expect(envois().map((une) => [...une].sort())).toEqual([['jeter', 'vider'], ['vider']]);
	await expect(section.getByRole('checkbox', { checked: false })).toHaveCount(1);
});

test('deux cases coup sur coup : aucune des deux ne se perd', async ({ page }) => {
	const { section, envois, garde } = await ouvrir(page);
	await expect(section.getByRole('checkbox')).toHaveCount(12);
	await section.getByRole('checkbox').evaluateAll((cases) => { for (const une of [cases[0], cases[5], cases[11]]) (une as HTMLElement).click(); });
	await expect.poll(() => envois().length).toBe(3);
	await expect(section.getByRole('checkbox', { checked: false })).toHaveCount(3);
	expect([...garde.preferences.refus_ia].sort()).toEqual(['jeter', 'reglages', 'videos']);
});

test('au clavier : la barre d’espace décoche', async ({ page }) => {
	const { la } = await ouvrir(page);
	await la('Écrire des textes').focus();
	await page.keyboard.press('Space');
	await expect(la('Écrire des textes')).not.toBeChecked();
	await expect(la('Écrire des textes')).toBeFocused();
});

test('le moteur refuse : l’avis le dit, et la case reste comme elle est vraiment', async ({ page }) => {
	const { la } = await ouvrir(page, [], { changer_preference: REFUS });
	await la('Écrire des textes').click();
	await expect(page.locator('.avis[data-erreur]')).toContainText(PHRASE);
	await expect(la('Écrire des textes')).toBeChecked();
});

test('lecture en erreur : aucune case devinée, puis « Réessayer »', async ({ page }) => {
	const refus: { preferences?: Erreur } = { preferences: REFUS };
	const { section } = await ouvrir(page, [], refus);
	await expect(section).toContainText(PHRASE);
	await expect(section.getByRole('checkbox')).toHaveCount(0);
	delete refus.preferences;
	await section.getByRole('button', { name: 'Réessayer' }).click();
	await expect(section.getByRole('checkbox')).toHaveCount(12);
});

test('une IA revient à une sauvegarde : l’avis reste, et mène aux sauvegardes', async ({ page }) => {
	await page.clock.install();
	const joue = await banc(page, { idees: [] });
	await page.goto('/#/reglages/ia');
	await expect(page.getByRole('region', { name: 'Ce que tu permets à ton IA' })).toBeVisible();
	await joue.annoncer({ type: 'retour_par_ia' });
	const avis = page.locator('.avis');
	await expect(avis).toBeVisible();
	await page.clock.runFor(11_000);
	await expect(avis).toContainText("Une IA a remis Régie à l'état d'une sauvegarde.");
	await capture(page, 'droits-ia-retour');
	await avis.getByRole('button', { name: 'Voir les sauvegardes' }).click();
	await expect(page.getByRole('heading', { name: 'Sauvegardes', exact: true })).toBeVisible();
	await sansFauteGrave(page);
});

test('une IA prépare un envoi : l’avis reste, et montre le code', async ({ page }) => {
	const code = Array.from({ length: 25 }, (_, y) => Array.from({ length: 25 }, (__, x) => ((x * 7 + y * 3 + x * y) % 5 < 2 ? '1' : '0')).join(''));
	await page.clock.install();
	const joue = await banc(page, { idees: [], envoi: envoiVu({ code, fichiers: ['montage.mp4'] }) });
	await page.goto('/#/reglages/ia');
	await expect(page.getByRole('region', { name: 'Ce que tu permets à ton IA' })).toBeVisible();
	await joue.annoncer({ type: 'envoi_par_ia' });
	const avis = page.locator('.avis');
	await expect(avis).toBeVisible();
	await page.clock.runFor(11_000);
	await expect(avis).toContainText('Une IA a préparé un envoi vers ton téléphone.');
	await capture(page, 'droits-ia-envoi-avis');
	await avis.getByRole('button', { name: 'Voir le code' }).click();
	const feuille = page.getByRole('dialog', { name: 'Envoi au téléphone' });
	await expect(feuille.getByRole('img', { name: 'Code à scanner pour ouvrir la page sur ton téléphone' })).toBeVisible();
	await expect(feuille).toContainText('montage.mp4');
	expect(joue.demandes.some(({ type }) => type === 'ouvrir_envoi')).toBe(false);
	await capture(page, 'droits-ia-envoi');
	await sansFauteGrave(page);
});
