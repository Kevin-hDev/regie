// Ce que l'accueil retient des vidéos : celles à finir d'abord, ce qui leur manque, les dernières modifiées.
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { SANS, majuscule } from '../../textes/accueil.ts';
import { combien } from '../../textes/francais.ts';
import { FICHIERS } from '../../textes/videos.ts';
import { cleEtape, filtrer, lireFiltres } from '../videos/filtres.ts';

const SANS_FILTRE = lireFiltres(new URLSearchParams());
const manquants = ({ manque }: VideoVue): Exigence[] => manque.filter(({ maintenant }) => maintenant).map(({ quoi }) => quoi);

/** La plus proche de la publication d'abord : les étapes restantes, car les listes n'ont pas toutes la même longueur. */
export function aFinir(videos: VideoVue[], listes: ListeEtapes[]): VideoVue[] {
	const restantes = new Map(listes.flatMap(({ id: liste, etapes }) => etapes.map(({ id }, rang) => [cleEtape({ type: 'en_cours', liste, etape: id }), etapes.length - rang] as const)));
	const reste = ({ etape }: VideoVue) => restantes.get(cleEtape(etape)) ?? Number.MAX_SAFE_INTEGER;
	return filtrer(videos, ['finir'], SANS_FILTRE).sort((a, b) => reste(a) - reste(b));
}

export const recentes = (videos: VideoVue[]): VideoVue[] => filtrer(videos, ['finir', 'publiees'], SANS_FILTRE);

/** « 3 sans couverture, 1 avec des retours » */
export function resumeManques(videos: VideoVue[]): string {
	const tous = videos.flatMap(manquants);
	return (Object.keys(SANS) as Exigence[])
		.map((quoi) => ({ quoi, nombre: tous.filter((un) => un === quoi).length }))
		.filter(({ nombre }) => nombre > 0)
		.map(({ quoi, nombre }) => combien(nombre, SANS[quoi], SANS[quoi]))
		.join(', ');
}

/** Sous une affiche. « Pas encore de vidéo » n'est dit que si l'étape en réclame une. */
export function ceQuiManque(video: VideoVue): string[] {
	const fichier = video.fichier === 'present' || video.fichier === 'aucun' ? [] : [FICHIERS[video.fichier].nom];
	return [...fichier, ...manquants(video).map((quoi) => majuscule(SANS[quoi]))];
}
