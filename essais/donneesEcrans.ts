// Des vidéos et un atelier inventés, pour les essais du lancement, des vidéos et des réglages.
import type { Page } from '@playwright/test';
import type { AtelierVu } from '../ecrans/plateforme/contrat/AtelierVu.ts';
import type { ListeEtapes } from '../ecrans/plateforme/contrat/ListeEtapes.ts';
import type { Proposition } from '../ecrans/plateforme/contrat/Proposition.ts';
import type { VideoVue } from '../ecrans/plateforme/contrat/VideoVue.ts';

export const LISTES: ListeEtapes[] = [{ id: 'l', nom: 'Vidéo courte', etapes: [
	{ id: 'idee', nom: 'Idée', exigences: [] },
	{ id: 'script', nom: 'Script', exigences: ['script'] },
	{ id: 'montage', nom: 'Tournage et montage', exigences: ['video'] },
	{ id: 'finition', nom: 'Finition', exigences: ['couverture', 'legende'] },
	{ id: 'prete', nom: 'Prête', exigences: [] },
] }];

export const atelier = (autre: Partial<AtelierVu> = {}): AtelierVu => ({
	fiche: { version: 1, id: 'a', revision: 1, listes: LISTES, sources: [], comptes: [], lecons: [], polices_retirees: [], cree_le: '2026-01-01T00:00:00Z' },
	exemple: false, lieu: '/Documents/Régie', sans_projet: { montre: 'Mes vidéos', choisi: false },
	sources: [{ id: 's', nom: 'Mes vidéos', decoupe: 'dossier', lieu: '/Films/Mes vidéos', presente: true, videos: 16, usage: 'videos', sons: 0, nouvelles: { montre: 'Vidéos de Régie', choisi: false } }],
	...autre,
});

const SUJETS = ['Le pain sans pétrir', 'Trois nœuds à connaître', 'Ranger son atelier', 'Une balade au lac', 'Réparer une lampe', 'Le potager en hiver', 'Dessiner une main', 'Accorder sa guitare'];
export const EN_COURS = (etape: string) => ({ type: 'en_cours', liste: 'l', etape }) as const;

export const video = (rang: number, autre: Partial<VideoVue> = {}): VideoVue => ({
	id: `v${rang}`, titre: rang <= SUJETS.length ? SUJETS[rang - 1] : `${SUJETS[rang % SUJETS.length]}, partie ${rang}`,
	source: 's', dossier: '', etape: EN_COURS('finition'), fichier: 'present',
	mesures: { duree_s: 30 + (rang % 90), largeur: 1080, hauteur: 1920, images_par_s: 30, codec_video: 'h264', codec_son: 'aac' },
	affiche: `affiche-${rang % 6}`, retours_ouverts: 0, sorties: [], manque: [], montage: false, hors_montages: false,
	modifiee_le: new Date(Date.UTC(2026, 5, 1) - rang * 3_600_000).toISOString(),
	...autre,
});

export const lot = (nombre: number, autre: Partial<VideoVue> = {}): VideoVue[] => Array.from({ length: nombre }, (_, rang) => video(rang + 1, autre));

export const proposition = (nombre: number, autre: Partial<Proposition> = {}): Proposition => ({
	nom: 'Mes vidéos', lieu: '/Films/Mes vidéos', decoupe: 'dossier', laisses: 0, tronque: false, sons_seuls: 0,
	videos: Array.from({ length: nombre }, (_, rang) => ({ titre: video(rang + 1).titre, dossier: `d${rang}`, fichiers: 4, pieces: { regarder: 'montage.mp4', couverture: 'couverture.jpg', script: 'script.md' } })),
	...autre,
});

/** Des affiches unies, une teinte par numéro. */
export const affiches = (page: Page) => page.route('**/affiche-*', (route) => {
	const teinte = Number(route.request().url().split('-').at(-1)) * 57;
	return route.fulfill({ contentType: 'image/svg+xml', body: `<svg xmlns="http://www.w3.org/2000/svg" width="90" height="160"><rect width="90" height="160" fill="hsl(${teinte} 35% 38%)"/><circle cx="45" cy="62" r="24" fill="hsl(${teinte} 45% 62%)"/></svg>` });
});

/** Ce que la page reçoit d'elle-même : des annonces ou des fichiers déposés, à chaque reconnexion du flux. */
export async function annonces(page: Page, quoi: () => { nom: 'message' | 'depot'; donnees: unknown }[]): Promise<void> {
	await page.route('**/evenements', (route) => route.fulfill({
		contentType: 'text/event-stream',
		body: `retry: 150\n\n${quoi().map(({ nom, donnees }) => `event: ${nom}\ndata: ${JSON.stringify(donnees)}\n\n`).join('')}`,
	}));
}
