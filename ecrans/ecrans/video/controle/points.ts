// Ce que l'écran sait d'un point : son ordre, son nom, s'il se met de côté, et ce qui le règle.
import type { Constat } from '../../../plateforme/contrat/Constat.ts';
import type { EtatPoint } from '../../../plateforme/contrat/EtatPoint.ts';
import type { Lecon } from '../../../plateforme/contrat/Lecon.ts';
import type { PointControle } from '../../../plateforme/contrat/PointControle.ts';
import type { Sujet } from '../../../plateforme/contrat/Sujet.ts';
import * as T from '../../../textes/controle.ts';

const RANGS: Record<EtatPoint, number> = { a_regler: 0, pas_verifie: 1, ecarte: 2, bon: 3 };
/** Ce qui reste d'abord ; à état égal, l'ordre du moteur. */
export const parUrgence = (points: PointControle[]): PointControle[] => points.toSorted((un, autre) => RANGS[un.etat] - RANGS[autre.etat]);

export const cleSujet = (sujet: Sujet): string => (sujet.type === 'lecon' ? `lecon-${sujet.lecon}` : sujet.type);

export const nomSujet = (sujet: Sujet, lecons: Lecon[]): string => (sujet.type === 'lecon' ? (lecons.find(({ id }) => id === sujet.lecon)?.consigne.phrase ?? T.LECON) : T.SUJETS[sujet.type]);

/** Sans compte ou sans fichier, il n'y a rien à contrôler : ces deux points ne se mettent pas de côté. */
export const S_ECARTE: Record<Sujet['type'], boolean> = { compte: false, fichier: false, format: true, duree: true, volume: true, figes: true, couverture: true, legende: true, musique: true, credits: true, zones: true, retours: true, lecon: true };

export type Remede = keyof typeof T.OUVRIR_VOLET | 'mesurer';
/** null : rien d'autre à ouvrir ; ça se règle sur la ligne même. */
const REMEDES: Record<Constat['type'], Remede | null> = {
	pas_mesure: null, a_regarder: null, present: null, sans_compte: null, compte_a_choisir: null, sans_reseau: null,
	fichier_absent: 'fichiers', autre_taille: 'fichiers', codec_image: 'fichiers', codec_son: 'fichiers', trop_courte: 'fichiers', trop_longue: 'fichiers',
	sans_son: 'mesurer', niveau: 'mesurer', crete: 'mesurer', fige: null, sans_couverture: 'couverture', forme_couverture: 'couverture', sans_legende: 'legende', legende_longue: 'legende',
	musique_a_choisir: 'musique', musique_a_poser: 'musique', morceaux_inconnus: 'musique', morceau_retire: 'musique', morceau: 'musique', sans_credit: 'legende', retours_ouverts: 'retours',
};
export const remedes = (constats: Constat[]): Remede[] => [...new Set(constats.flatMap(({ type }) => REMEDES[type] ?? []))];
