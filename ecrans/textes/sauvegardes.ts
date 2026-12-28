// Les sauvegardes des notes de Régie.
import { dit } from '../langue/dire.ts';
import type { MotifSauvegarde } from '../plateforme/contrat/MotifSauvegarde.ts';
import { jourHeure } from './temps.ts';

export const SAUVEGARDES = dit('Sauvegardes');
export const AIDE = dit('Régie copie ses notes une fois par jour. Tes vidéos et tes musiques ne sont pas copiées.');
export const AUCUNE = dit("Aucune sauvegarde pour l'instant.");
export const derniere = (le: string): string => dit`Dernière sauvegarde : ${jourHeure(le)}`;
export const RATEE = dit("La sauvegarde du jour n'a pas pu se faire");
export const retourIa = (le: string): string => dit`Le ${jourHeure(le)}, une IA a remis Régie à l'état d'une sauvegarde`;
export const ratee = (cause: string): string => dit`La sauvegarde du jour n'a pas pu se faire. ${cause}`;
export const SAUVEGARDER = dit('Sauvegarder maintenant');
export const FAITE = dit('Sauvegarde faite.');
export const GARDEES = dit('Sauvegardes gardées');
export const GARDEES_AIDE = dit('Régie en garde autant de chaque sorte : du jour, à ta demande, à celle de ton IA, avant un retour. Elle en garde un peu plus avant un retour de ton IA.');
export const NOMBRES: [number, string][] = [3, 7, 14, 30, 60].map((nombre) => [nombre, String(nombre)]);
export const toutes = (nombre: number): string => dit`Toutes les sauvegardes (${nombre})`;
export const MOTIFS: Record<MotifSauvegarde, string> = { jour: dit('Du jour'), main: dit('À ta demande'), retour: dit('Avant un retour'), ia: dit('À la demande de ton IA'), retour_ia: dit('Avant un retour de ton IA') };
export const REVENIR = dit('Revenir à celle-ci');
export const revenirA = (le: string): string => dit`Revenir à celle-ci : ${jourHeure(le)}`;
export const revenue = (le: string): string => dit`Régie est revenue au ${jourHeure(le)}.`;
export const DANS_L_EXEMPLE = dit("Pas de sauvegarde dans l'exemple : il se refait tout seul.");
