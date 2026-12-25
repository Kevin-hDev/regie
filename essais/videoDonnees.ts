// Des vidéos fictives pour les essais de l'écran d'une vidéo, leurs médias, et les annonces jouées.
// Les médias se fabriquent avec FFmpeg au premier essai, dans .cache/, jamais dans le dépôt.
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import type { Page } from '@playwright/test';
import type { Action } from '../ecrans/plateforme/contrat/Action.ts';
import type { Erreur } from '../ecrans/plateforme/contrat/Erreur.ts';
import type { Evenement } from '../ecrans/plateforme/contrat/Evenement.ts';
import type { FichierVu } from '../ecrans/plateforme/contrat/FichierVu.ts';
import type { Retour } from '../ecrans/plateforme/contrat/Retour.ts';
import type { VideoDetail } from '../ecrans/plateforme/contrat/VideoDetail.ts';
import { bancJoue, demarrage } from './bancJoue.ts';

const DOSSIER = '.cache/essais/medias';
const TAILLES = { vertical: '360x640', horizontal: '640x360', carre: '480x480' };

function fabriquer(): void {
	mkdirSync(DOSSIER, { recursive: true });
	const son = ['-f', 'lavfi', '-i', 'sine=f=440:beep_factor=4:d=12'];
	const ffmpeg = (fichier: string, args: string[]) => { if (!existsSync(`${DOSSIER}/${fichier}`)) execFileSync('ffmpeg', ['-v', 'error', '-y', ...args, `${DOSSIER}/${fichier}`]); };
	for (const [nom, taille] of Object.entries(TAILLES)) ffmpeg(`${nom}.webm`, ['-f', 'lavfi', '-i', `testsrc2=s=${taille}:r=30:d=12`, ...son, '-c:v', 'libvpx-vp9', '-b:v', '300k', '-deadline', 'realtime', '-c:a', 'libopus', '-shortest']);
	ffmpeg('son.webm', [...son, '-c:a', 'libopus']);
	writeFileSync(`${DOSSIER}/illisible.mp4`, 'pas une video');
}

export type Forme = keyof typeof TAILLES | 'son' | 'illisible';
const fichier = (nom: string, genre: FichierVu['genre'], suite: Partial<FichierVu> = {}): FichierVu => ({ chemin: nom, nom, genre, octets: 2_400_000, modifie_le: '2026-03-04T10:20:00Z', role: null, adresse: null, ...suite });
export const retour = (id: string, instant_s: number, texte: string, suite: Partial<Retour> = {}): Retour => ({ id, instant_s, texte, point: null, etat: 'ouvert', reponse: null, par: 'utilisateur', cree_le: '2026-03-04T10:20:00Z', ...suite });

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
		vue: { id, titre, source: 's', etape: { type: 'en_cours', liste: 'l', etape: 'montage' }, fichier: 'present', mesures: { duree_s: 12, largeur, hauteur, images_par_s: son ? null : 30, codec_video: 'vp9', codec_son: 'opus' }, affiche: null, retours_ouverts: retours.filter(({ etat }) => etat === 'ouvert').length, manque: [{ quoi: 'couverture', etape: 'Montage', maintenant: true }], modifiee_le: '2026-03-04T10:20:00Z' },
		fiche: { version: 1, id, revision: 1, titre, source: 's', dossier: id, pieces: { regarder: { chemin: nom, repere: { octets: 1, bouts: 'x' }, choisi: false }, script: { chemin: 'script.txt', repere: { octets: 1, bouts: 'x' }, choisi: false } }, ecartes: [], etape: { type: 'en_cours', liste: 'l', etape: 'montage' }, retours, creee_le: '2026-03-04T10:20:00Z', modifiee_le: '2026-03-04T10:20:00Z' },
		fichiers: liste,
		tronque: false,
	};
}

const ATELIER = { fiche: { version: 1, id: 'a', revision: 1, listes: [{ id: 'l', nom: 'Vidéos courtes', etapes: [{ id: 'montage', nom: 'Montage', exigences: [] }, { id: 'relecture', nom: 'Relecture', exigences: [] }] }], sources: [], cree_le: '' }, exemple: false, lieu: 'l', sources: [] };

export type Banc = { demandes: Action[]; annoncer: (evenement: Evenement) => Promise<void> };

/** Le banc joué, plus les médias (avec les demandes de morceaux, pour se déplacer) et des annonces à la demande. */
export async function banc(page: Page, reponses: Parameters<typeof bancJoue>[1], refus: { [T in Action['type']]?: Erreur } = {}): Promise<Banc> {
	fabriquer();
	const vues = typeof reponses.video === 'object' && reponses.video !== null ? [(reponses.video as VideoDetail).vue] : [];
	const demandes = await bancJoue(page, { demarrage: demarrage(ATELIER), videos: vues, travaux: [], ...reponses }, refus);
	await page.route('**/m/**', (route) => {
		const nom = new URL(route.request().url()).pathname.split('/').at(-1)!;
		const corps = readFileSync(`${DOSSIER}/${nom}`);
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
	await page.goto('/#/video/v1');
	return joue;
}
