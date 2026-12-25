// Les changements possibles d'une liste d'étapes. Chacun rend toutes les listes : Régie les reçoit d'un bloc.
import type { Exigence } from '../../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';

export const ETAPES_MIN = 2;
export const ETAPES_MAX = 12;
export const LISTES_MAX = 20;
export const NOM_MAX = 200;

type Etapes = ListeEtapes['etapes'];

export const changerListe = (listes: ListeEtapes[], id: string, change: (liste: ListeEtapes) => ListeEtapes): ListeEtapes[] =>
	listes.map((liste) => (liste.id === id ? change(liste) : liste));

export const changerEtapes = (listes: ListeEtapes[], id: string, change: (etapes: Etapes) => Etapes): ListeEtapes[] =>
	changerListe(listes, id, (liste) => ({ ...liste, etapes: change(liste.etapes) }));

export function deplacer(etapes: Etapes, depuis: number, vers: number): Etapes {
	if (vers < 0 || vers >= etapes.length || depuis === vers) return etapes;
	const suite = [...etapes];
	suite.splice(vers, 0, ...suite.splice(depuis, 1));
	return suite;
}

export const basculerExigence = (exigences: Exigence[], une: Exigence): Exigence[] =>
	exigences.includes(une) ? exigences.filter((autre) => autre !== une) : [...exigences, une];
