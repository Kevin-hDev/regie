// L'historique d'une vidéo, et ce que disent annuler et rétablir.
import { dit } from '../langue/dire.ts';

export const HISTORIQUE = dit('Historique de la vidéo');
export const ANNULER = dit('Annuler');
export const RETABLIR = dit('Rétablir');
export const RIEN_A_ANNULER = dit('Rien à annuler dans cette vidéo.');
export const RIEN_A_RETABLIR = dit('Rien à rétablir dans cette vidéo.');
export const RIEN = dit("Rien n'a encore été fait sur cette vidéo.");
export const AVANT_TOUT = dit('Avant tout ça');
export const ICI = dit('La vidéo en est ici');
export const ANNULEES = dit('Annulées');
export const FAITES = dit('Faites');
export const PLUS_ANNULABLE = dit("Ne s'annule plus : la même chose a encore changé depuis.");
export const retabli = (quoi: string): string => dit`Rétabli : ${quoi}`;
export const revenuA = (quoi: string): string => dit`La vidéo est revenue à : ${quoi}`;
export const REVENU_AVANT = dit('La vidéo est revenue à son état de départ.');
export const REVENIR_A = dit('Revenir à ce moment : ');
