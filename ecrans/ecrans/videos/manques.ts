// Ce qu'une vidéo n'a pas en quittant son étape : Régie le dit et laisse passer.
import type { Etape } from '../../plateforme/contrat/Etape.ts';
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';

/** `manque` porte sur l'étape de la vidéo et les suivantes : ne compte que ce qu'on enjambe. */
export function enjambes(video: VideoVue, vers: Etape, listes: ListeEtapes[]): Exigence[] {
	const { etape } = video;
	if (etape.type !== 'en_cours' || vers.type === 'abandonnee' || vers.type === 'a_trier') return [];
	if (vers.type === 'publiee') return video.manque.map(({ quoi }) => quoi);
	if (vers.liste !== etape.liste) return [];
	const rangs = listes.find(({ id }) => id === etape.liste)?.etapes.map(({ id }) => id) ?? [];
	const arrivee = rangs.indexOf(vers.etape);
	return video.manque.filter((un) => rangs.indexOf(un.etape) < arrivee).map(({ quoi }) => quoi);
}
