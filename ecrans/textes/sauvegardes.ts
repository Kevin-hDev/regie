// Les sauvegardes des notes de Régie.
import { dit } from '../langue/dire.ts';
import type { MotifSauvegarde } from '../plateforme/contrat/MotifSauvegarde.ts';
import { jourHeure } from './temps.ts';

export const SAUVEGARDES = dit('Sauvegardes');
export const AIDE = dit('Régie copie ses notes une fois par jour. Tes vidéos et tes musiques ne sont pas copiées.');
export const AUCUNE = dit("Aucune sauvegarde pour l'instant.");
export const derniere = (le: string): string => dit`Dernière sauvegarde : ${jourHeure(le)}`;
export const SAUVEGARDER = dit('Sauvegarder maintenant');
export const FAITE = dit('Sauvegarde faite.');
export const GARDEES = dit('Sauvegardes gardées');
export const GARDEES_AIDE = dit('Ce nombre vaut à part pour celles du jour, celles que tu demandes et celles faites avant un retour.');
export const NOMBRES: [number, string][] = [3, 7, 14, 30, 60].map((nombre) => [nombre, String(nombre)]);
export const toutes = (nombre: number): string => dit`Toutes les sauvegardes (${nombre})`;
export const MOTIFS: Record<MotifSauvegarde, string> = { jour: dit('Du jour'), main: dit('À ta demande'), retour: dit('Avant un retour') };
export const REVENIR = dit('Revenir à celle-ci');
export const revenirA = (le: string): string => dit`Revenir à celle-ci : ${jourHeure(le)}`;
export const revenue = (le: string): string => dit`Régie est revenue au ${jourHeure(le)}.`;
export const DANS_L_EXEMPLE = dit("Pas de sauvegarde dans l'exemple : il se refait tout seul.");
