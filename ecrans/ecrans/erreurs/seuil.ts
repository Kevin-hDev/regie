// À partir de quelle durée une image arrêtée devient une erreur.
import { FIGE_MIN_S } from '../../plateforme/contrat/bornes.ts';

export const SEUIL_DEPART_S = 1.5;

/** Juste sous la durée de l'image arrêtée qu'on prend en exemple, pour que Régie signale les pareilles. */
export const seuilSous = (dureeS: number): number => Math.max(FIGE_MIN_S, Math.min(SEUIL_DEPART_S, (Math.ceil(Math.round(dureeS * 1000) / 100) - 1) / 10));
