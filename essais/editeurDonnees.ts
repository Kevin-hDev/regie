// Un montage inventé, ses sons de bibliothèque et ses images, pour les essais de l'écran.
import type { ElementVu } from '../ecrans/plateforme/contrat/ElementVu.ts';
import type { MediaMontage } from '../ecrans/plateforme/contrat/MediaMontage.ts';
import type { MediaVu } from '../ecrans/plateforme/contrat/MediaVu.ts';
import type { MontageLu } from '../ecrans/plateforme/contrat/MontageLu.ts';
import type { MontageVu } from '../ecrans/plateforme/contrat/MontageVu.ts';
import type { Page } from '@playwright/test';
import { banc, detail } from './videoDonnees.ts';
import { video } from './donneesEcrans.ts';

const mesures = (duree_s: number) => ({ duree_s, largeur: 1080, hauteur: 1920, images_par_s: 30, codec_video: 'h264', codec_son: 'aac' });
export const media = (id: string, nom: string, duree_s = 8, genre: MediaMontage['genre'] = 'video'): MediaMontage =>
	({ id, nom, genre, mesures: { ...mesures(duree_s), ...(genre === 'image' && { codec_son: null }) }, origine: { type: 'fichier', source: 's', chemin: `v1/${nom}`, repere: { octets: 1, bouts: 'x' } } });
export const mediaVu = (suite: Partial<MediaVu> = {}): MediaVu => ({ fichier: 'present', legere: null, original: null, bande: null, panne: null, ...suite });
const bande = (rang: number) => ({ adresse: `m/bande-${rang}.svg`, pas_s: 1, colonnes: 3, nombre: 3, largeur: 90, hauteur: 160 });

export const MEDIAS = [media('m1', 'semis.mp4', 8), media('m2', 'arrosage.mp4', 12), media('m3', 'recolte.jpg', 0, 'image'), media('m4', 'compost.mp4', 21)];

export function montageVu({ medias = MEDIAS, pose = ['m1', 'm2'], suite = {} as Partial<MontageVu>, vus = {} as Record<string, MediaVu> } = {}): MontageVu {
	return {
		montage: {
			version: 1, video: 'v1', revision: 3, format: { proportions: '9:16', images_par_s: 30, fond: 'noir' }, plans_muets: false, medias,
			plans: pose.map((id, rang) => ({ id: `p${rang}`, media: id, debut_s: 0, duree_s: 3, cadrage: { mode: 'remplir', zoom: 1, rotation: 0, x: 0, y: 0, opacite: 1, miroir: false, coupe: { gauche: 0, haut: 0, droite: 0, bas: 0 } }, volume: 1, fondu_debut_s: 0, fondu_fin_s: 0, muet: false, compte_comme_voix: false })),
			pistes: [], modifie_le: '2026-03-04T10:20:00Z',
		},
		medias: Object.fromEntries(medias.map((un, rang) => [un.id, vus[un.id] ?? mediaVu({ bande: bande(rang) })])),
		sons: [], voix: [], a_preparer: 0, lecture_seule: false, ...suite,
	};
}
export const ouvert = (vu = montageVu()): MontageLu => ({ type: 'ouvert', vu });

export const element = (id: string, titre: string, rayon: ElementVu['rayon'] = 'musique', auteur = 'Atelier des sons'): ElementVu =>
	({ id, rayon, titre, auteur, etiquettes: [], licence: null, mesures: mesures(42), adresse: 'm/son.webm', vignette: null, alertes: [], videos: 0, cree_le: '2026-03-04T10:20:00Z' });
export const SONS = [element('e1', 'Matin au jardin'), element('e2', 'Pluie douce'), element('e3', 'Coup de sécateur', 'bruitage')];

const travail = (id: string, genre: string) => ({ id, genre, video: 'v1', etat: { type: 'en_cours', part: 0.4 } });

/** Un banc qui joue le montage de « Recette du pain ». */
export async function ouvrirMontage(page: Page, lu: MontageLu | (() => MontageLu) = ouvert(), reponses: Parameters<typeof banc>[1] = {}, refus: Parameters<typeof banc>[2] = {}) {
	const joue = await banc(page, {
		videos: [video(1, { id: 'v1', titre: 'Recette du pain', montage: true, affiche: null })], video: detail('vertical'),
		lire_montage: lu, changer_montage: { action: 'a9', revision: 4, modifie_le: '2026-03-04T10:21:00Z' }, preparer_montage: travail('t1', 'preparer_montage'), ajouter_au_montage: travail('t2', 'ajouter_au_montage'), travaux: [], bibliotheque: SONS, ...reponses,
	}, refus);
	await page.route('**/m/bande-*', (route) => {
		const teinte = Number(route.request().url().match(/bande-(\d)/)?.[1] ?? 0) * 85 + 20;
		return route.fulfill({ contentType: 'image/svg+xml', body: `<svg xmlns="http://www.w3.org/2000/svg" width="270" height="160"><rect width="270" height="160" fill="hsl(${teinte} 35% 34%)"/><circle cx="135" cy="66" r="30" fill="hsl(${teinte} 45% 62%)"/></svg>` });
	});
	await page.goto('/#/montage/v1');
	return joue;
}
