// Un montage inventé avec tout ce que ses pistes savent montrer : plans coupés, photo, voix, musique et bruitages.
import type { Locator, Page } from '@playwright/test';
import type { MediaMontage } from '../ecrans/plateforme/contrat/MediaMontage.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import type { Partie } from '../ecrans/plateforme/contrat/Partie.ts';
import type { PisteMontage } from '../ecrans/plateforme/contrat/PisteMontage.ts';
import type { Plan } from '../ecrans/plateforme/contrat/Plan.ts';
import { element, media, mediaVu } from './editeurDonnees.ts';
import { servir } from './montageFichiers.ts';
import { ouvrirVivant } from './moteurMontage.ts';

const PAS_S = 0.5;
const son = (id: string, nom: string, duree_s: number): MediaMontage => ({ ...media(id, nom, duree_s, 'son'), origine: { type: 'bibliotheque' } });
const VIDEOS = [media('semis', 'semis.mp4', 8), media('arrosage', 'arrosage.mp4', 12), media('compost', 'compost.mp4', 21)];
const PHOTO = media('recolte', 'recolte.jpg', 0, 'image');
const VOIX = [son('v1', 'Au printemps', 7), son('v2', "L'arrosage du soir", 9), son('v3', 'La récolte', 6)];
const SONS = [son('matin', 'Matin au jardin', 42), son('secateur', 'Coup de sécateur', 1.2), son('porte', 'Porte du jardin', 2)];
export const BIBLIOTHEQUE = [element('matin', 'Matin au jardin'), element('pluie', 'Pluie douce'), element('secateur', 'Coup de sécateur', 'bruitage'), element('porte', 'Porte du jardin', 'bruitage'), element('v1', 'Au printemps', 'voix')];

export const plan = (id: string, de: string, duree_s: number, suite: Partial<Plan> = {}): Plan => ({
	id, media: de, debut_s: 0, duree_s, cadrage: { mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: { gauche: 0, haut: 0, droite: 0, bas: 0 } },
	volume: 0, fondu_debut_s: 0, fondu_fin_s: 0, muet: false, compte_comme_voix: true, ...suite,
});
export const partie = (id: string, morceau: string, debut_s: number, duree_s: number | null, suite: Partial<Partie> = {}): Partie =>
	({ id, morceau, debut_s, depart_s: 0, duree_s, vitesse: 1, garder_hauteur: true, volume: 0, fondu_debut_s: 0, fondu_fin_s: 0, ...suite });
export const piste = (id: string, sorte: PisteMontage['sorte'], ...parties: Partie[]): PisteMontage => ({ id, sorte, coupee: false, parties });

/** Six plans, 24 s : semis 4, arrosage 5, compost 6, photo 3, compost 4, semis 2. */
const PLANS = [plan('a', 'semis', 4, { fondu_debut_s: 0.8 }), plan('b', 'arrosage', 5, { debut_s: 2 }), plan('c', 'compost', 6), plan('d', 'recolte', 3), plan('e', 'compost', 4, { debut_s: 10, muet: true }), plan('f', 'semis', 2, { debut_s: 5, fondu_fin_s: 1 })];
const PISTES = [
	piste('pv', 'voix', partie('sv1', 'v1', 0.5, 5.5), partie('sv2', 'v2', 7, 7.5), partie('sv3', 'v3', 16, 5)),
	piste('pm', 'musique', partie('sm', 'matin', 0, null, { volume: -19, fondu_fin_s: 1.5 })),
	piste('pb', 'bruitage', partie('sb1', 'secateur', 3.9, null, { volume: -12 }), partie('sb2', 'porte', 14.8, null, { volume: -12 })),
];

export function montagePlein({ plans = PLANS, pistes = PISTES, suite = {} as Partial<MontageVu>, perdu = null as string | null } = {}): MontageVu {
	const medias = [...VIDEOS, PHOTO, ...VOIX, ...SONS];
	return {
		montage: { version: 1, video: 'v1', revision: 3, format: { proportions: '9:16', images_par_s: 30, fond: 'noir' }, plans_muets: false, medias, plans, pistes, modifie_le: '2026-03-04T10:20:00Z' },
		medias: Object.fromEntries(medias.map(({ id, genre, mesures: { duree_s } }) => [id, mediaVu({
			fichier: id === perdu ? 'introuvable' : 'present', legere: genre === 'son' || id === perdu ? null : genre === 'image' ? 'essai/recolte.png' : 'essai/jardin.mp4',
			bande: genre === 'video' && id !== perdu ? { adresse: `m/images-${id}.svg`, pas_s: PAS_S, colonnes: 25, nombre: Math.ceil(duree_s / PAS_S), largeur: 54, hauteur: 96 } : null,
		})])),
		sons: medias.filter(({ genre }) => genre !== 'image').map(({ id }) => ({ media: id, vitesse: 1, garder_hauteur: true, adresse: 'essai/jardin.wav', niveaux: `m/niveaux-${id}` })),
		voix: [], a_preparer: 0, lecture_seule: false, ...suite,
	};
}

/** Une image par demi-seconde : un soleil qui traverse le ciel, pour voir de quel instant vient chacune. */
function images(id: string): string {
	const rang = VIDEOS.findIndex((une) => une.id === id);
	const nombre = Math.ceil((VIDEOS[rang]?.mesures.duree_s ?? 1) / PAS_S);
	const teinte = 95 + rang * 70;
	const lignes = Math.ceil(nombre / 25);
	const une = (ici: number) => { const [x, y] = [(ici % 25) * 54, Math.floor(ici / 25) * 96]; const part = ici / nombre; return `<rect x="${x}" y="${y}" width="54" height="96" fill="hsl(${teinte} 30% ${26 + 20 * part}%)"/><rect x="${x}" y="${y + 62}" width="54" height="34" fill="hsl(${teinte} 34% 18%)"/><circle cx="${x + 6 + 42 * part}" cy="${y + 34}" r="8" fill="hsl(45 90% 66%)"/>`; };
	return `<svg xmlns="http://www.w3.org/2000/svg" width="${25 * 54}" height="${lignes * 96}">${Array.from({ length: nombre }, (_, ici) => une(ici)).join('')}</svg>`;
}
/** Des phrases et des silences, à dix millisecondes par octet. */
function niveaux(id: string): Buffer {
	const parole = id.startsWith('v') || VIDEOS.some((une) => une.id === id);
	const duree_s = [...VIDEOS, ...VOIX, ...SONS].find((un) => un.id === id)?.mesures.duree_s ?? 1;
	return Buffer.from(Array.from({ length: Math.round(duree_s * 100) }, (_, rang) => {
		const t = rang / 100;
		if (parole && t % 2.4 > 2) return 255;
		const force = parole ? Math.abs(Math.sin(t * 9)) * (0.55 + 0.45 * Math.sin(t * 2.1)) : id === 'matin' ? 0.55 + 0.35 * Math.sin(t * 3) * Math.sin(t * 0.7) : Math.exp(-4 * t);
		return Math.min(254, Math.round(-40 * Math.log10(Math.max(0.01, force)) + 6 + ((rang * 37) % 9)));
	}));
}

export async function ouvrirPlein(page: Page, vu: MontageVu = montagePlein(), reponses: Parameters<typeof ouvrirVivant>[2] = {}) {
	await servir(page);
	const vivant = await ouvrirVivant(page, vu, { bibliotheque: BIBLIOTHEQUE, ...reponses });
	await page.route('**/m/images-*', (route) => route.fulfill({ contentType: 'image/svg+xml', body: images(/images-(\w+)/.exec(route.request().url())![1]) }));
	await page.route('**/m/niveaux-*', (route) => route.fulfill({ contentType: 'application/octet-stream', body: niveaux(/niveaux-(\w+)/.exec(route.request().url())![1]) }));
	return vivant;
}

export const pose = (page: Page, id: string): Locator => page.locator(`[data-partie="${id}"]`);
export const bout = (page: Page, id: string, cote: 'debut' | 'fin'): Locator => page.locator('.morceau', { has: pose(page, id) }).locator(`[data-bout="${cote}"]`);
/** Ce que mesure une seconde sur les pistes, d'après un plan qu'on voit. */
export const pxParS = async (page: Page, id = 'a', dureeS = 4): Promise<number> => (await page.locator('.morceau', { has: pose(page, id) }).boundingBox())!.width / dureeS;
/** Met le trait de lecture à `t`, d'un clic sur la règle, au milieu de l'image : au bord, l'arrondi donnerait celle d'avant. */
export async function auTrait(page: Page, t: number): Promise<void> {
	const s = await pxParS(page);
	const regle = page.locator('.pistes-montage .graduations');
	await regle.click({ position: { x: (t + 1 / 60) * s, y: ((await regle.boundingBox())!).height / 2 } });
}
/** Les plans du moteur, dans l'ordre : « a 4 », « b 5 »… Au dixième : un pixel de la règle vaut une image. */
export const suite = ({ etat }: { etat: { vu: MontageVu } }): string[] => etat.vu.montage.plans.map(({ id, duree_s }) => `${id.length > 2 ? 'neuf' : id} ${Math.round(duree_s * 10) / 10}`);
