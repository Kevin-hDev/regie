// La porte des IA : la section des réglages et l'avis quand une IA écrit.
import { dit } from '../langue/dire.ts';
import { fr } from './francais.ts';

export const CONNECTER_IA = dit('Connecter une IA');
export const PHRASE = dit("Une IA installée sur cet ordinateur, comme Claude Code, peut tenir Régie à ta place.");
export const LAISSER = dit('Laisser une IA se connecter');
export const POUR_CLAUDE = dit('Pour Claude Code');
export const CLAUDE_A_BRANCHER = dit("Un clic lui donne le mode d'emploi de Régie et ses outils, pour toutes ses conversations sur cet ordinateur.");
export const BRANCHER = dit('Brancher Claude Code');
export const CLAUDE_BRANCHE = dit("Branché. Il connaît Régie dès sa prochaine conversation, et son mode d'emploi suit les mises à jour de Régie.");
export const DEBRANCHER = dit('Débrancher Claude Code');
export const AIDE_CLAUDE = dit("Colle ces deux lignes dans un terminal, une seule fois. Elles lui donnent le mode d'emploi de Régie et ses outils.");
export const POUR_AUTRE = dit('Pour une autre IA');
export const AIDE_AUTRE = dit('Ajoute ce réglage là où elle le demande.');
/** Ce que copie chaque bouton, pour un lecteur d'écran. */
export const LES_LIGNES = dit('les lignes pour Claude Code');
export const LE_REGLAGE = dit('le réglage pour une autre IA');
export const AUCUNE_DEMANDE = dit("Aucune demande depuis l'ouverture de Régie.");
export const derniereDemande = (quand: string): string => fr(dit`Dernière demande : ${quand}`);
export const SE_REVEILLE = dit("Fermée, Régie se réveille sans fenêtre quand ton IA l'appelle.");
export const ENVOI_PREPARE = dit('Une IA a préparé un envoi vers ton téléphone.');
export const VOIR_LE_CODE = dit('Voir le code¦code à scanner');
export const RETOUR_FAIT = dit('Une IA a remis Régie à l\'état d\'une sauvegarde.');
export const VOIR_LES_SAUVEGARDES = dit('Voir les sauvegardes');
export const uneIa = (quoi: string): string => dit`Une IA : ${quoi}`;
