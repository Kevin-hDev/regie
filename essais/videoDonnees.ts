// Des vidéos fictives pour les essais de l'écran d'une vidéo, leurs médias, et les annonces jouées.
import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Decoupe } from '../ecrans/plateforme/contrat/Decoupe.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Evenement } from '../ecrans/plateforme/contrat/Evenement.ts';
import type { FichierVu } from '../ecrans/plateforme/contrat/FichierVu.ts';
import type { Retour } from '../ecrans/plateforme/contrat/Retour.ts';
import type { VideoDetail } from '../ecrans/plateforme/contrat/VideoDetail.ts';
import { bancJoue, demarrage } from './bancJoue.ts';
import { DOSSIER, TAILLES, fabriquer } from './medias.ts';

export type Forme = keyof typeof TAILLES | 'son' | 'illisible';
const fichier = (nom: string, genre: FichierVu['genre'], suite: Partial<FichierVu> = {}): FichierVu => ({ chemin: nom, nom, genre, octets: 2_400_000, modifie_le: '2026-03-04T10:20:00Z', role: null, adresse: null, ...suite });
export const retour = (id: string, instant_s: number, texte: string, suite: Partial<Retour> = {}): Retour => ({ id, instant_s, texte, point: null, etat: 'ouvert', reponse: null, reponse_par: 'utilisateur', par: 'utilisateur', cree_le: '2026-03-04T10:20:00Z', ...suite });

export function detail(forme: Forme = 'vertical', { retours = [] as Retour[], id = 'v1', titre = 'Recette du pain', fichiers = undefined as FichierVu[] | undefined } = {}): VideoDetail {
	const nom = forme === 'illisible' ? 'illisible.mp4' : `${forme}.webm`;
	const son = forme === 'son';
	const [largeur, hauteur] = son || forme === 'illisible' ? [null, null] : TAILLES[forme].split('x').map(Number);
	const liste = fichiers ?? [
		fichier(nom, son ? 'son' : 'video', { role: 'regarder', adresse: `m/${nom}` }),
		fichier('brouillon.webm', son ? 'son' : 'video', { adresse: 'm/vertical.webm' }),
		fichier('script.txt', 'texte', { role: 'script', octets: 1200 }),
		fichier('notes.md', 'texte', { octets: 300 }),
		fichier('affiche.jpg', 'image', { role: 'couverture' }),
	];
	return {
		vue: { id, titre, source: 's', dossier: '', etape: { type: 'en_cours', liste: 'l', etape: 'montage' }, fichier: 'present', mesures: { duree_s: 12, largeur, hauteur, images_par_s: son ? null : 30, codec_video: 'vp9', codec_son: 'opus' }, affiche: null, retours_ouverts: retours.filter(({ etat }) => etat === 'ouvert').length, sorties: [], montage: false, hors_montages: false, manque: [{ quoi: 'couverture', etape: 'Montage', maintenant: true }], modifiee_le: '2026-03-04T10:20:00Z' },
		fiche: { version: 1, id, revision: 1, titre, source: 's', dossier: id, pieces: { regarder: { chemin: nom, repere: { octets: 1, bouts: 'x' }, choisi: false }, script: { chemin: 'script.txt', repere: { octets: 1, bouts: 'x' }, choisi: false } }, ecartes: [], etape: { type: 'en_cours', liste: 'l', etape: 'montage' }, retours, musique: { choix: 'a_choisir', deja: [], pistes: [] }, legendes: {}, controle: { compte: null, sans: [], decisions: [], voulus: [] }, fabriques: {}, lecons_vues: [], sorties: {}, idee: null, accroche: null, hors_montages: null, creee_le: '2026-03-04T10:20:00Z', modifiee_le: '2026-03-04T10:20:00Z' },
		fichiers: liste,
		tronque: false,
		musique: { morceaux: [], retires: [], credits: [], depart: null, pose: 'jamais' },
		controle: null,
	};
}

export const ATELIER = { fiche: { version: 1, id: 'a', revision: 1, listes: [{ id: 'l', nom: 'Vidéos courtes', etapes: [{ id: 'montage', nom: 'Montage', exigences: [] }, { id: 'relecture', nom: 'Relecture', exigences: [] }] }], sources: [], comptes: [], lecons: [], cree_le: '' }, exemple: false, lieu: 'l', sans_projet: { montre: 'Mes vidéos', choisi: false }, sources: [{ id: 's', nom: 'Vidéos', decoupe: 'dossier' as Decoupe, lieu: 'v', presente: true, videos: 1, nouvelles: { montre: 'Vidéos de Régie', choisi: false } }] };

export type Banc = { demandes: Action[]; annoncer: (evenement: Evenement) => Promise<void> };

/** Le banc joué, plus les médias (avec les demandes de morceaux, pour se déplacer) et des annonces à la demande. */
export async function banc(page: Page, reponses: Parameters<typeof bancJoue>[1], refus: { [T in Action['type']]?: Erreur } = {}): Promise<Banc> {
	fabriquer();
	const vues = typeof reponses.video === 'object' && reponses.video !== null ? [(reponses.video as VideoDetail).vue] : [];
	const demandes = await bancJoue(page, { demarrage: demarrage(ATELIER), videos: vues, travaux: [], onde: [], bibliotheque: [], historique: [], lecons: [], ...reponses }, refus);
	await page.route('**/m/**', (route) => {
		const nom = new URL(route.request().url()).pathname.split('/').at(-1)!;
		const corps = nom === 'illisible.mp4' ? Buffer.from('pas une video') : readFileSync(`${DOSSIER}/${nom}`);
		const type = nom.endsWith('.mp4') ? 'video/mp4' : 'video/webm';
		const morceau = /bytes=(\d+)-(\d*)/.exec(route.request().headers().range ?? '');
		if (!morceau) return route.fulfill({ body: corps, contentType: type, headers: { 'accept-ranges': 'bytes' } });
		const debut = Number(morceau[1]);
		const fin = morceau[2] ? Number(morceau[2]) : corps.length - 1;
		return route.fulfill({ status: 206, body: corps.subarray(debut, fin + 1), contentType: type, headers: { 'accept-ranges': 'bytes', 'content-range': `bytes ${debut}-${fin}/${corps.length}` } });
	});
	// Le flux se rouvre toutes les 100 ms : chaque réponse emporte les annonces qui attendent.
	const attente: { evenement: Evenement; parti: () => void }[] = [];
	await page.route('**/evenements', (route) => {
		const partantes = attente.splice(0);
		const corps = partantes.map(({ evenement }) => `data: ${JSON.stringify(evenement)}\n\n`).join('');
		return route.fulfill({ contentType: 'text/event-stream', body: `retry: 100\n\n${corps}` }).then(() => partantes.forEach(({ parti }) => parti()));
	});
	return { demandes, annoncer: (evenement) => new Promise((parti) => { attente.push({ evenement, parti }); }) };
}

export const lecture = (page: Page) => page.evaluate(() => { const video = document.querySelector('video')!; return { instant: video.currentTime, arretee: video.paused }; });

export const FAIT = { action: 'a1' };
export const jouer = (page: Page) => page.waitForFunction(() => (document.querySelector('video')?.readyState ?? 0) >= 2);
export const bouton = (page: Page, name: string) => page.getByRole('button', { name, exact: true });

/** L'écran d'une vidéo, où chaque geste réussit. */
export async function ouvrir(page: Page, forme: Forme = 'vertical', options: Parameters<typeof detail>[1] = {}): Promise<Banc> {
	const joue = await banc(page, { video: detail(forme, options), ajouter_retour: FAIT, modifier_retour: FAIT, retirer_retour: FAIT, designer: FAIT, renommer: FAIT, classer: FAIT });
	await page.goto('/#/video/v1?onglet=retours');
	return joue;
}
