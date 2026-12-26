// Ce que l'accueil retient des vidéos : celles à finir d'abord, les prêtes, ce qui leur manque, les dernières modifiées.
import { etatDe, sortiesDe, type EtatSortie, type Sortie } from '../../donnees/sorties.ts';
import type { ActionPassee } from '../../plateforme/contrat/ActionPassee.ts';
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { SANS, majuscule } from '../../textes/accueil.ts';
import { combien } from '../../textes/francais.ts';
import { ajouterJours } from '../../textes/jours.ts';
import { QUESTION_POSEE } from '../../textes/questions.ts';
import { cleJour } from '../../textes/temps.ts';
import { FICHIERS } from '../../textes/videos.ts';
import { cleEtape, filtrer, garder, lireFiltres, suivie } from '../videos/filtres.ts';

const SANS_FILTRE = lireFiltres(new URLSearchParams());
const manquants = ({ manque }: VideoVue): Exigence[] => manque.filter(({ maintenant }) => maintenant).map(({ quoi }) => quoi);

/** La plus proche de la publication d'abord : les étapes restantes, car les listes n'ont pas toutes la même longueur. */
export function aFinir(videos: VideoVue[], listes: ListeEtapes[]): VideoVue[] {
	const restantes = new Map(listes.flatMap(({ id: liste, etapes }) => etapes.map(({ id }, rang) => [cleEtape({ type: 'en_cours', liste, etape: id }), etapes.length - rang] as const)));
	const reste = ({ etape }: VideoVue) => restantes.get(cleEtape(etape)) ?? Number.MAX_SAFE_INTEGER;
	return filtrer(videos, garder('finir', listes), SANS_FILTRE).sort((a, b) => reste(a) - reste(b));
}

export const pretes = (videos: VideoVue[], listes: ListeEtapes[]): VideoVue[] => filtrer(videos, garder('pretes', listes), SANS_FILTRE);
export const recentes = (videos: VideoVue[]): VideoVue[] => filtrer(videos, suivie, SANS_FILTRE);

const JOURS = 7;
/** Ce qui attend une réponse et ce qui sort bientôt, dans l'ordre ; ce qui est en ligne, le plus récent d'abord. */
export function sortiesAccueil(videos: VideoVue[], maintenant: number): Record<'aConfirmer' | 'aVenir' | 'passees', Sortie[]> {
	const toutes = sortiesDe(videos);
	const dans = (etat: EtatSortie) => toutes.filter((sortie) => etatDe(sortie, maintenant) === etat);
	const limite = ajouterJours(cleJour(maintenant), JOURS);
	return { aConfirmer: dans('a_confirmer'), aVenir: dans('prevue').filter(({ le }) => cleJour(le) <= limite), passees: dans('en_ligne').reverse() };
}

/** Une semaine : au-delà, l'historique des Réglages suffit. Une question posée se lit déjà dans son groupe. */
export function faitParLIa(actions: ActionPassee[], maintenant: number): ActionPassee[] {
	const debut = ajouterJours(cleJour(maintenant), -JOURS);
	return actions.filter(({ par, annulee, quoi, le }) => par === 'ia' && !annulee && quoi !== QUESTION_POSEE && cleJour(le) >= debut);
}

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
