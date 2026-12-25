// Une vidéo en montage et une bibliothèque fictives. Le moteur joué retient ce qu'on lui envoie, comme le vrai, et l'annonce.
import type { Locator, Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { ElementVu } from '../ecrans/plateforme/contrat/ElementVu.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Partie } from '../ecrans/plateforme/contrat/Partie.ts';
import type { Piste } from '../ecrans/plateforme/contrat/Piste.ts';
import type { VideoDetail } from '../ecrans/plateforme/contrat/VideoDetail.ts';
import { banc, detail, type Banc, type Forme } from './videoDonnees.ts';

const element = (id: string, titre: string, auteur: string, suite: Partial<ElementVu> = {}): ElementVu => ({ id, rayon: 'musique', titre, auteur, etiquettes: [], licence: 'cc_by', mesures: { duree_s: 12, largeur: null, hauteur: null, images_par_s: null, codec_video: null, codec_son: 'opus' }, adresse: 'm/son.webm', vignette: null, alertes: [], videos: 0, cree_le: '2026-03-04T10:20:00Z', ...suite });
export const BIBLIOTHEQUE: ElementVu[] = [
	element('matin', 'Matin clair', 'Alba Fictive'),
	element('pluie', 'Pluie fine', 'Noé Inventé', { licence: 'cc_by_nc', alertes: [{ type: 'non_commercial' }] }),
	element('marche', 'Longue marche', 'Alba Fictive'),
	element('cloche', 'Petite cloche', 'Studio Exemple', { rayon: 'bruitage' }),
	element('perdu', 'Vent du soir', 'Noé Inventé', { adresse: null, alertes: [{ type: 'fichier_absent' }] }),
	element('photo', 'Table en bois', 'Studio Exemple', { rayon: 'image', adresse: 'm/affiche.jpg' }),
	element('fond', 'Mur bleu', 'Studio Exemple', { rayon: 'image', adresse: 'm/affiche.jpg' }),
];
export const partie = (id: string, morceau: string, debut_s: number, suite: Partial<Partie> = {}): Partie => ({ id, morceau, debut_s, depart_s: 0, duree_s: null, vitesse: 1, garder_hauteur: true, volume: -19, fondu_debut_s: 0, fondu_fin_s: 1.5, ...suite });
export const piste = (id: string, ...parties: Partie[]): Piste => ({ id, coupee: false, parties });
export const ONDE = Array.from({ length: 1000 }, (_, rang) => Math.round(60 + 60 * Math.sin(rang / 9) * Math.sin(rang / 70) + (rang * 37) % 90));

type Options = { pistes?: Piste[]; forme?: Forme; onglet?: string; regler?: (etat: VideoDetail) => void; reponses?: Parameters<typeof banc>[1]; refus?: { [T in Action['type']]?: Erreur } };
export type Montage = Banc & { etat: VideoDetail; /** Ce que l'écran a envoyé, d'un seul type. */ envois: <T extends Action['type']>(type: T) => Extract<Action, { type: T }>[]; dire: () => Promise<void> };

export async function montage(page: Page, { pistes = [], forme, onglet = 'musique', regler, reponses = {}, refus = {} }: Options = {}): Promise<Montage> {
	const etat = detail(forme);
	const nom = etat.fichiers[0].adresse!;
	etat.fiche.musique = { choix: pistes.length > 0 ? 'ici' : 'a_choisir', deja: [], pistes };
	etat.musique = { ...etat.musique, depart: nom, morceaux: BIBLIOTHEQUE.filter(({ id }) => pistes.some(({ parties }) => parties.some(({ morceau }) => morceau === id))) };
	regler?.(etat);
	let actions = 0;
	let dire = async () => {};
	const change = (faire: (action: never) => void) => (action: unknown) => {
		faire(action as never);
		etat.fiche.revision += 1;
		actions += 1;
		void dire();
		return { action: `a${actions}` };
	};
	const joue = await banc(page, {
		video: () => etat, videos: [etat.vue], bibliotheque: BIBLIOTHEQUE, onde: ONDE, historique: [],
		changer_musique: change(({ pistes: suivantes }: Extract<Action, { type: 'changer_musique' }>) => {
			etat.fiche.musique = { ...etat.fiche.musique, choix: 'ici', pistes: suivantes };
			etat.musique.morceaux = BIBLIOTHEQUE.filter(({ id }) => suivantes.some(({ parties }) => parties.some(({ morceau }) => morceau === id)));
			if (etat.musique.pose === 'a_jour') etat.musique.pose = 'depassee';
		}),
		choisir_musique: change(({ choix, deja }: Extract<Action, { type: 'choisir_musique' }>) => { etat.fiche.musique = { ...etat.fiche.musique, choix, deja }; }),
		ecrire_legende: change(({ reseau, texte }: Extract<Action, { type: 'ecrire_legende' }>) => { if (texte.trim() === '') delete etat.fiche.legendes[reseau]; else etat.fiche.legendes[reseau] = texte; }),
		fabriquer_couverture: change(() => {}),
		...reponses,
	}, refus);
	dire = () => joue.annoncer({ type: 'videos', videos: ['v1'] });
	await page.goto(`/#/video/v1${onglet === '' ? '' : `?onglet=${onglet}`}`);
	return { ...joue, etat, dire, envois: (type) => joue.demandes.filter((une) => une.type === type) as never };
}

export const morceau = (page: Page, id: string) => page.locator(`[data-partie="${id}"]`);
export const poigneeDe = (page: Page, id: string, quoi: 'data-bout' | 'data-coin', cote: 'debut' | 'fin') => page.locator('.morceau', { has: morceau(page, id) }).locator(`[${quoi}="${cote}"]`);
/** La largeur d'une seconde sur les pistes. */
export const parSeconde = (page: Page) => page.locator('.piste.image .rail').evaluate((rail) => rail.clientWidth / 12);

/** Tire à la souris, en plusieurs pas comme une main, et lâche sauf si on demande de tenir. */
export async function tirer(page: Page, cible: Locator, dx: number, dy = 0, { tenir = false, pas = 8, /** Où l'attraper dans sa largeur. */ prise = 0.5 } = {}): Promise<void> {
	const { x, y, width, height } = (await cible.boundingBox())!;
	const [departX, departY] = [x + width * prise, y + height / 2];
	await page.mouse.move(departX, departY);
	await page.mouse.down();
	await page.mouse.move(departX + dx, departY + dy, { steps: pas });
	if (!tenir) await page.mouse.up();
}
