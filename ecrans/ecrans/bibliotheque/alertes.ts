// Ce qu'il faut savoir avant de se servir d'un élément : le plus grave d'abord.
import type { Alerte } from '../../plateforme/contrat/Alerte.ts';
import type { Element } from '../../plateforme/contrat/Element.ts';
import { ALERTES } from '../../textes/bibliotheque.ts';

/** 0 : le plus grave. D'abord ce qui empêche de s'en servir, puis ce que la licence interdit, puis ce qu'il reste à noter ; Content ID prévient seulement. */
const GRAVITE: Record<Alerte['type'], number> = {
	fichier_absent: 0, reclamation_ouverte: 1, expiree: 2, licence_a_completer: 3, expire_bientot: 4,
	modification_interdite: 5, non_commercial: 6, sans_preuve: 7, credit_incomplet: 8, content_id: 9,
};

export const parGravite = (alertes: Alerte[]): Alerte[] => alertes.toSorted((a, b) => GRAVITE[a.type] - GRAVITE[b.type]);

export const motsDe = (alerte: Alerte): { nom: string; phrase: string } => (ALERTES[alerte.type] as (une: Alerte) => { nom: string; phrase: string })(alerte);

export type Manque = 'licence' | 'auteur' | 'lien' | 'preuve';
/** Sans licence, tout ce qui est vide ; ensuite, seulement ce que Régie dit manquer pour elle. Une voix n'a pas besoin de licence. */
export function aCompleter({ rayon, licence, auteur, lien, preuves }: Pick<Element, 'rayon' | 'licence' | 'auteur' | 'lien'> & { preuves: unknown[] }, alertes: Alerte[]): Manque[] {
	if (rayon === 'voix' && licence === null) return [];
	const dit = (type: Alerte['type']) => licence === null || alertes.some((alerte) => alerte.type === type);
	const manques: [Manque, boolean][] = [
		['licence', licence === null],
		['auteur', auteur === '' && dit('credit_incomplet')],
		['lien', lien === '' && dit('credit_incomplet')],
		['preuve', preuves.length === 0 && dit('sans_preuve')],
	];
	return manques.filter(([, manque]) => manque).map(([quoi]) => quoi);
}
