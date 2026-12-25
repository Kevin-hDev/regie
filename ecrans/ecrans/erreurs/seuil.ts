// À partir de quelle durée une image arrêtée devient une erreur.
import { FIGE_DEPART_S, FIGE_MIN_S } from '../../plateforme/contrat/bornes.ts';

/** Au plus la durée de l'image arrêtée qu'on prend en exemple, pour que Régie signale les pareilles. */
export const seuilPour = (dureeS: number): number => Math.max(FIGE_MIN_S, Math.min(FIGE_DEPART_S, Math.floor(Math.round(dureeS * 1000) / 100) / 10));
