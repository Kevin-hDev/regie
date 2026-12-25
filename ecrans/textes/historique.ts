// L'historique d'une vidéo, et ce que disent annuler et rétablir.

export const HISTORIQUE = 'Historique de la vidéo';
export const ANNULER = 'Annuler';
export const RETABLIR = 'Rétablir';
export const RIEN_A_ANNULER = 'Rien à annuler dans cette vidéo.';
export const RIEN_A_RETABLIR = 'Rien à rétablir dans cette vidéo.';
export const RIEN = "Rien n'a encore été fait sur cette vidéo.";
export const AVANT_TOUT = 'Avant tout ça';
export const ICI = 'La vidéo en est ici';
export const ANNULEES = 'Annulées';
export const FAITES = 'Faites';
export const PLUS_ANNULABLE = "Ne s'annule plus : la même chose a encore changé depuis.";
export const retabli = (quoi: string): string => `Rétabli : ${quoi}`;
export const revenuA = (quoi: string): string => `La vidéo est revenue à : ${quoi}`;
export const REVENU_AVANT = 'La vidéo est revenue à son état de départ.';
export const REVENIR_A = 'Revenir à ce moment : ';
