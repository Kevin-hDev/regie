// Ce que chaque vue garde, et l'ordre des vidéos. Les filtres vivent dans l'adresse, le tri aussi.
import { lieu } from '../../langue/dire.ts';
import { estADater, estAFinir, estDansMontages, estSortie } from '../../donnees/etapes.ts';
import { estProgrammee, prochaine } from '../../donnees/sorties.ts';
import { RECHERCHE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Etape } from '../../plateforme/contrat/Etape.ts';
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { contient } from '../../textes/francais.ts';
import { estDans, lieuDe } from './dossiers.ts';

export type Vue = 'montages' | 'a-trier' | 'finir' | 'pretes' | 'toutes' | 'programmees' | 'publiees';
export type Tri = 'date' | 'titre' | 'duree' | 'sortie' | 'dossier';
export type Filtres = { mots: string; etapes: string[]; manque: Exigence[]; retours: boolean; /** Un lieu : voir dossiers.ts. */ dossier: string | null; tri: Tri };

const GARDER: Record<Vue, (video: VideoVue, listes: ListeEtapes[]) => boolean> = {
	'a-trier': ({ etape }) => etape.type === 'a_trier',
	montages: estDansMontages,
	finir: estAFinir,
	pretes: estADater,
	toutes: () => true,
	programmees: estProgrammee,
	publiees: estSortie,
};
export const garder = (vue: Vue, listes: ListeEtapes[]) => (video: VideoVue): boolean => GARDER[vue](video, listes);
/** Tout ce qui a sa colonne : chaque étape, puis « En ligne ». */
export const suivie = ({ etape }: VideoVue): boolean => etape.type === 'en_cours' || etape.type === 'publiee';

/** Une étape, d'un seul mot, pour l'adresse et les colonnes. */
export const cleEtape = (etape: Etape): string => (etape.type === 'en_cours' ? `${etape.liste}:${etape.etape}` : etape.type);
export const etapeDeCle = (cle: string): Etape => {
	const [liste, etape] = cle.split(':');
	return etape === undefined ? ({ type: liste } as Etape) : { type: 'en_cours', liste, etape };
};

const EXIGENCES: Exigence[] = ['video', 'script', 'couverture', 'legende', 'musique', 'aucun_retour', 'controle'];
const liste = (texte: string | null): string[] => (texte ?? '').split(',').filter(Boolean);

/** Le premier est celui de départ. Ce qui va sortir se lit par date de sortie ; ce qu'on trie, dossier par dossier. */
export const trisDe = (vue: Vue): Tri[] => [...(vue === 'programmees' ? ['sortie' as const] : vue === 'a-trier' ? ['dossier' as const] : []), 'date', 'titre', 'duree'];

export function lireFiltres(parametres: URLSearchParams, vue: Vue = 'toutes'): Filtres {
	const tri = parametres.get('tri');
	const tris = trisDe(vue);
	return {
		mots: (parametres.get('q') ?? '').slice(0, RECHERCHE_CARACTERES),
		etapes: liste(parametres.get('etape')),
		manque: liste(parametres.get('manque')).filter((un): un is Exigence => (EXIGENCES as string[]).includes(un)),
		retours: parametres.get('retours') === 'oui',
		dossier: parametres.get('dossier'),
		tri: tris.find((un) => un === tri) ?? tris[0],
	};
}

export const nombreDeFiltres = ({ etapes, manque, retours, dossier }: Filtres): number => etapes.length + manque.length + Number(retours) + Number(dossier !== null);

const quand = (video: VideoVue): number => Date.parse(prochaine(video)?.le ?? '') || Infinity;
const { compare } = new Intl.Collator(lieu(), { numeric: true });
// La tabulation se range avant l'espace et le tiret : un dossier reste d'un seul tenant, sans « Été bis » au milieu de « Été ».
const place = (video: VideoVue): string => lieuDe(video).replaceAll('/', '\t');
const ORDRES: Record<Tri, (a: VideoVue, b: VideoVue) => number> = {
	date: (a, b) => b.modifiee_le.localeCompare(a.modifiee_le),
	titre: (a, b) => compare(a.titre, b.titre),
	duree: (a, b) => (b.mesures?.duree_s ?? -1) - (a.mesures?.duree_s ?? -1),
	sortie: (a, b) => quand(a) - quand(b),
	dossier: (a, b) => compare(place(a), place(b)) || compare(a.titre, b.titre),
};

/** `depart` : ce que la vue garde, avant les filtres. */
export function filtrer(videos: VideoVue[], depart: (video: VideoVue) => boolean, { mots, etapes, manque, retours, dossier, tri }: Filtres): VideoVue[] {
	return videos.filter((video) => depart(video)
		&& (etapes.length === 0 || etapes.includes(cleEtape(video.etape)))
		&& manque.every((quoi) => video.manque.some((un) => un.quoi === quoi && un.maintenant))
		&& (!retours || video.retours_ouverts > 0)
		&& (dossier === null || estDans(video, dossier))
		&& (mots === '' || contient(video.titre, mots)))
		.sort(ORDRES[tri]);
}
