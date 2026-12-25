// Ce que chaque vue garde, et l'ordre des vidéos. Les filtres vivent dans l'adresse, le tri aussi.
import { RECHERCHE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Etape } from '../../plateforme/contrat/Etape.ts';
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { contient } from '../../textes/francais.ts';

export type Vue = 'a-trier' | 'finir' | 'toutes' | 'publiees';
export type Tri = 'date' | 'titre' | 'duree';
export type Filtres = { mots: string; etapes: string[]; manque: Exigence[]; retours: boolean; dossier: string | null; tri: Tri };

const GARDER: Record<Vue, (video: VideoVue) => boolean> = {
	'a-trier': ({ etape }) => etape.type === 'a_trier',
	finir: ({ etape }) => etape.type === 'en_cours',
	toutes: () => true,
	publiees: ({ etape }) => etape.type === 'publiee',
};

/** Une étape, d'un seul mot, pour l'adresse et les colonnes. */
export const cleEtape = (etape: Etape): string => (etape.type === 'en_cours' ? `${etape.liste}:${etape.etape}` : etape.type);
export const etapeDeCle = (cle: string): Etape => {
	const [liste, etape] = cle.split(':');
	return etape === undefined ? ({ type: liste } as Etape) : { type: 'en_cours', liste, etape };
};

const EXIGENCES: Exigence[] = ['video', 'script', 'couverture', 'legende', 'musique', 'aucun_retour', 'controle'];
const liste = (texte: string | null): string[] => (texte ?? '').split(',').filter(Boolean);

export function lireFiltres(parametres: URLSearchParams): Filtres {
	const tri = parametres.get('tri');
	return {
		mots: (parametres.get('q') ?? '').slice(0, RECHERCHE_CARACTERES),
		etapes: liste(parametres.get('etape')),
		manque: liste(parametres.get('manque')).filter((un): un is Exigence => (EXIGENCES as string[]).includes(un)),
		retours: parametres.get('retours') === 'oui',
		dossier: parametres.get('dossier'),
		tri: tri === 'titre' || tri === 'duree' ? tri : 'date',
	};
}

export const nombreDeFiltres = ({ etapes, manque, retours, dossier }: Filtres): number => etapes.length + manque.length + Number(retours) + Number(dossier !== null);

const ORDRES: Record<Tri, (a: VideoVue, b: VideoVue) => number> = {
	date: (a, b) => b.modifiee_le.localeCompare(a.modifiee_le),
	titre: (a, b) => a.titre.localeCompare(b.titre, 'fr', { numeric: true }),
	duree: (a, b) => (b.mesures?.duree_s ?? -1) - (a.mesures?.duree_s ?? -1),
};

/** `vues` : plusieurs points de départ à la fois, pour les colonnes. */
export function filtrer(videos: VideoVue[], vues: Vue[], { mots, etapes, manque, retours, dossier, tri }: Filtres): VideoVue[] {
	return videos.filter((video) => vues.some((vue) => GARDER[vue](video))
		&& (etapes.length === 0 || etapes.includes(cleEtape(video.etape)))
		&& manque.every((quoi) => video.manque.some((un) => un.quoi === quoi && un.maintenant))
		&& (!retours || video.retours_ouverts > 0)
		&& (dossier === null || video.source === dossier)
		&& (mots === '' || contient(video.titre, mots)))
		.sort(ORDRES[tri]);
}
