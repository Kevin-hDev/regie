// Les mots des pistes d'un montage : leurs noms, leurs outils, et ce qui empêche un outil.
import { dit } from '../langue/dire.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { EMPECHEMENTS, piste } from './musique.ts';

/** Au-delà de la première, une piste porte son rang : « Voix 2 ». */
const numerotee = (nom: string) => (rang: number, combien: number): string => (combien > 1 ? `${nom} ${rang}` : nom);
export const PISTES_SONS: Record<Exclude<Rayon, 'image'>, (rang: number, combien: number) => string> = { voix: numerotee(dit('Voix')), musique: piste, bruitage: numerotee(dit('Bruitages')) };
export const sonDe = (piste: string, coupee: boolean): string => (coupee ? dit`Remettre le son : ${piste}` : dit`Couper le son : ${piste}`);

export const ENLEVER_AVANT = dit('Enlever ce qui est avant');
export const ENLEVER_APRES = dit('Enlever ce qui est après');
export const DETACHER = dit('Détacher le son');
export const DEPLACER = dit('Déplacer');
/** « Couper ici » fend un plan en deux ; celui-ci l'emporte. */
export const EMPORTER = dit('Couper pour coller ailleurs');
export const COLLER = dit('Coller au trait de lecture');
export const AIMANT = dit('Aimant');
export const ZOOM = dit('Zoom des pistes');
export const VOIR_TOUT = dit('Voir tout');
export const SON_COUPE = dit('son coupé');
export const image = (rang: number): string => dit`${rang} im.`;
export const poserAuTrait = (nom: string): string => dit`Poser « ${nom} » au trait de lecture`;
export const AU_TRAIT = dit('Poser au trait de lecture');

/** Dites après le nom de l'outil : « Couper ici : … ». */
export const RAISONS = {
	rien_dessous: dit("mets d'abord le trait de lecture sur un plan"),
	aucun_dessous: dit("mets d'abord le trait de lecture sur ce que tu as choisi"),
	choisir_dabord: dit("choisis d'abord un plan ou un son"),
	trop_pres_du_bord: dit("le trait est trop près d'un bord"),
	dans_un_fondu: dit('ici, le son monte ou descend'),
	trop_de_sons: dit('ce montage a trop de sons ou de pistes'),
	apres_la_fin: dit('une musique commencerait après la fin'),
	rien_copie: dit("copie d'abord quelque chose"),
	autre_montage: dit("ce que tu as copié vient d'un autre montage"),
	suit_la_voix: dit('un sous-titre suit la voix, il ne se règle pas ici'),
	vitesse: dit('remets d\'abord ce plan à la vitesse 1×'),
	lecture_seule: dit('mets Régie à jour pour modifier ce montage'),
};
/** Une piste de sons refuse un geste. */
export const REFUS = {
	trop_de_pistes: dit('Ce montage a trop de pistes. Pose ce son à un endroit libre.'),
	trop_de_morceaux: dit('Ce montage a trop de sons.'),
	hors_du_morceau: dit("Le trait est trop près d'un bord."),
	dans_un_fondu: EMPECHEMENTS.dans_un_fondu,
};
