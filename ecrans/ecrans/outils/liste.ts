// La liste de la boîte à outils : en mémoire de la page, elle survit au changement d'écran, pas à la fermeture.
import { useSyncExternalStore } from 'react';
import { OUTILS_FICHIERS } from '../../plateforme/contrat/bornes.ts';
import type { Cible } from '../../plateforme/contrat/Cible.ts';
import { tropDeFichiers } from '../../textes/outils.ts';

let liste: Cible[] = [];
const oreilles = new Set<() => void>();
function noter(suivante: Cible[]): void {
	liste = suivante;
	oreilles.forEach((oreille) => oreille());
}

export const cleCible = (cible: Cible): string => JSON.stringify(cible);

export function ajouterAuxOutils(cibles: Cible[], dire: (texte: string, options: { erreur: boolean }) => void): void {
	const connues = new Set(liste.map(cleCible));
	const nouvelles = cibles.filter((cible) => !connues.has(cleCible(cible)));
	const place = OUTILS_FICHIERS - liste.length;
	if (nouvelles.length > place) dire(tropDeFichiers(OUTILS_FICHIERS), { erreur: true });
	noter([...liste, ...nouvelles.slice(0, place)]);
}
export const retirerDesOutils = (cle: string): void => noter(liste.filter((une) => cleCible(une) !== cle));
export const useListeOutils = (): Cible[] => useSyncExternalStore((oreille) => { oreilles.add(oreille); return () => { oreilles.delete(oreille); }; }, () => liste);
