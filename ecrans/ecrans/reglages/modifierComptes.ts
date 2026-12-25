// Les changements possibles d'un compte, et la lecture de ce qui se tape. Régie reçoit tous les comptes d'un bloc.
import { COTE_MAX, COTE_MIN, INSTANT_MAX_S, LEGENDE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';
import type { CompteType } from '../../plateforme/contrat/CompteType.ts';
import type { Limites } from '../../plateforme/contrat/Limites.ts';
import type { Reseau } from '../../plateforme/contrat/Reseau.ts';
import type { Taille } from '../../plateforme/contrat/Taille.ts';
import { COMPTES_TYPES } from '../../plateforme/contrat/reseaux.ts';
import * as T from '../../textes/comptes.ts';

export const changerCompte = (comptes: Compte[], id: string, change: (compte: Compte) => Compte): Compte[] => comptes.map((compte) => (compte.id === id ? change(compte) : compte));

export const nouveauCompte = (id: string, nom: string, { reseaux, son, fige_s }: CompteType, coches: Reseau[]): Compte =>
	({ id, nom, reseaux: Object.fromEntries(coches.map((reseau) => [reseau, reseaux[reseau]!])), autre: '', son, fige_s });

const sens = ({ largeur, hauteur }: Taille) => Math.sign(largeur - hauteur);

/** Le modèle qui tient l'image dans le même sens que ce compte : un réseau ajouté plus tard en prend la taille. Sans taille à comparer, la vidéo courte. */
export function typeDe({ reseaux }: Compte): CompteType {
	const pareil = (type: CompteType) => (Object.keys(reseaux) as Reseau[]).some((reseau) => {
		const [sienne, proposee] = [reseaux[reseau]!.taille, type.reseaux[reseau]?.taille];
		return sienne !== null && proposee != null && sens(sienne) === sens(proposee);
	});
	return COMPTES_TYPES.find(pareil) ?? COMPTES_TYPES[0];
}

export function basculerReseau(compte: Compte, reseau: Reseau, oui: boolean): Compte {
	const { [reseau]: actuelles, ...reseaux } = compte.reseaux;
	return { ...compte, reseaux: oui ? { ...reseaux, [reseau]: actuelles ?? typeDe(compte).reseaux[reseau]! } : reseaux };
}

export type Saisies = Record<'largeur' | 'hauteur' | 'min' | 'max' | 'legende', string>;
const ecrire = (valeur: number | null | undefined) => (valeur == null ? '' : String(valeur).replace('.', ','));
export const saisiesDe = ({ taille, duree_min_s, duree_max_s, legende_max }: Limites): Saisies => ({ largeur: ecrire(taille?.largeur), hauteur: ecrire(taille?.hauteur), min: ecrire(duree_min_s), max: ecrire(duree_max_s), legende: ecrire(legende_max) });

/** null : rien d'écrit. NaN : pas un nombre. */
function lire(texte: string): number | null {
	const net = texte.replace(/\s/g, '').replace(',', '.');
	return net === '' ? null : /^\d+(\.\d+)?$/.test(net) ? Number(net) : Number.NaN;
}
const entier = (valeur: number | null, min: number, max: number) => valeur === null || (Number.isInteger(valeur) && valeur >= min && valeur <= max);

export function lireLimites(saisies: Saisies): { limites: Limites } | { champ: keyof Saisies; erreur: string } {
	const [largeur, hauteur, min, max, legende] = [saisies.largeur, saisies.hauteur, saisies.min, saisies.max, saisies.legende].map(lire);
	if (!entier(largeur, COTE_MIN, COTE_MAX)) return { champ: 'largeur', erreur: T.entre(COTE_MIN, COTE_MAX) };
	if (!entier(hauteur, COTE_MIN, COTE_MAX)) return { champ: 'hauteur', erreur: T.entre(COTE_MIN, COTE_MAX) };
	if ((largeur === null) !== (hauteur === null)) return { champ: largeur === null ? 'largeur' : 'hauteur', erreur: T.TAILLE_ENTIERE };
	for (const [champ, duree] of [['min', min], ['max', max]] as const) if (duree !== null && !(duree <= INSTANT_MAX_S)) return { champ, erreur: T.dureeEntre(INSTANT_MAX_S) };
	if (min !== null && max !== null && min >= max) return { champ: 'max', erreur: T.ORDRE };
	if (!entier(legende, 1, LEGENDE_CARACTERES)) return { champ: 'legende', erreur: T.entre(1, LEGENDE_CARACTERES) };
	return { limites: { taille: largeur === null || hauteur === null ? null : { largeur, hauteur }, duree_min_s: min, duree_max_s: max, legende_max: legende } };
}
