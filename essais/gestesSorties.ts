// Les gestes des sorties sur les vraies commandes, faits à l'écran comme une personne. Le banc a l'heure réelle : les dates se
// calculent d'après elle, à l'heure de Paris, celle de la page.
import { expect, type Page } from '@playwright/test';
import { creerCompte, dossier, ouvrir } from './gestesControle.ts';
import { bouton } from './videoDonnees.ts';
import type { VraiBanc } from './vraiBanc.ts';

const JOUR_MS = 86_400_000;
const EN_PARIS = new Intl.DateTimeFormat('en-CA', { timeZone: 'Europe/Paris', year: 'numeric', month: '2-digit', day: '2-digit', hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });

/** `cle` : la case du calendrier ; `jour` et `heure` : ce que la personne écrit. */
export function parisDe(le: Date | string | number) {
	const { year, month, day, hour, minute } = Object.fromEntries(EN_PARIS.formatToParts(new Date(le)).map((un) => [un.type, un.value]));
	return { cle: `${year}-${month}-${day}`, jour: `${day}/${month}/${year}`, heure: `${hour}:${minute}` };
}

/** Dans `jours` jours (négatif : avant aujourd'hui), à cette heure de Paris. */
export function aParis(jours: number, heure: string): Date {
	const naif = Date.parse(`${parisDe(Date.now() + jours * JOUR_MS).cle}T${heure}:00Z`);
	const lu = parisDe(naif);
	return new Date(2 * naif - Date.parse(`${lu.cle}T${lu.heure}:00Z`));
}

/** Le premier mardi après aujourd'hui : lui et le jeudi qui suit sont dans la même semaine, donc dans la même grille. */
export function joursAvantMardi(): number {
	let jours = 1;
	while (new Date(`${parisDe(Date.now() + jours * JOUR_MS).cle}T12:00:00Z`).getUTCDay() !== 2) jours += 1;
	return jours;
}

/** Une vidéo « Pain » et un compte TikTok et Instagram ; l'écran finit sur ses sorties. */
export async function pain(page: Page, reel: VraiBanc): Promise<string> {
	dossier(reel);
	await reel.preparer('Films', 'dossier');
	await creerCompte(page, reel);
	const video = await reel.id('Pain');
	await ouvrir(page, reel, video, 'sorties');
	return video;
}

export const ligne = (page: Page, reseau: string) => page.locator(`[data-reseau="${reseau.toLowerCase()}"]`);
const fenetre = (page: Page) => page.getByRole('dialog');
const saisie = (page: Page, nom: string) => fenetre(page).getByRole('textbox', { name: new RegExp(`^${nom}`) });

async function dater(page: Page, champ: string, quand: Date): Promise<void> {
	await saisie(page, champ).fill(parisDe(quand).jour);
	await saisie(page, 'Heure').fill(parisDe(quand).heure);
}

export async function programmer(page: Page, reseaux: string[], quand: Date): Promise<void> {
	await bouton(page, 'Planifier la sortie').click();
	await expect(fenetre(page).getByRole('switch', { name: /^TikTok/ })).toBeVisible();
	for (const interrupteur of await fenetre(page).getByRole('switch').all()) {
		const nom = (await interrupteur.textContent())!;
		if ((await interrupteur.isChecked()) !== reseaux.some((reseau) => nom.startsWith(reseau))) await interrupteur.click();
	}
	for (const reseau of reseaux) await expect(fenetre(page).getByRole('switch', { name: new RegExp(`^${reseau}`) })).toBeChecked();
	await dater(page, 'Jour', quand);
	await bouton(page, 'Mettre au calendrier').click();
	await expect(fenetre(page)).toHaveCount(0);
}

/** Depuis la ligne du réseau, quel que soit le nom que son état donne au bouton. Sans `quand`, l'heure proposée. */
export async function direEnLigne(page: Page, reseau: string, { lien = '', quand }: { lien?: string; quand?: Date } = {}): Promise<void> {
	await page.getByRole('button', { name: new RegExp(`^(Oui, elle est en ligne|Elle est en ligne|Déjà en ligne) : ${reseau}$`) }).click();
	if (quand) await dater(page, 'Sortie le', quand);
	await saisie(page, `Lien sur ${reseau}`).fill(lien);
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toHaveCount(0);
}

/** `chiffres` : par le nom du champ. */
export async function noterChiffres(page: Page, reseau: string, chiffres: Record<string, string>, quand?: Date): Promise<void> {
	await bouton(page, `Noter les chiffres : ${reseau}`).click();
	if (quand) await dater(page, 'Relevé le', quand);
	for (const [nom, valeur] of Object.entries(chiffres)) await saisie(page, nom).fill(valeur);
	await bouton(page, 'Noter').click();
	await expect(fenetre(page)).toHaveCount(0);
}
