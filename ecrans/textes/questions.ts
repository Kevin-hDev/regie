// Ce que l'accueil dit d'une IA qui a travaillé pendant l'absence de l'utilisateur.
import { combien } from './francais.ts';

export const ELLE_DEMANDE = 'Ton IA te demande';
export const ELLE_A_FAIT = 'Ce que ton IA a fait';
export const nombreQuestions = (nombre: number): string => combien(nombre, 'question', 'questions');
export const REPONSE = 'Ta réponse';
export const REPONDRE = 'Répondre';
export const AUTRE_REPONSE = 'Autre réponse';
export const LAISSE_TOMBER = 'Laisse tomber';
export const NOTEE = 'Réponse notée. Ton IA la lira à son prochain passage.';
/** Le nom que le moteur donne à cette action : la question se lit juste au-dessus. */
export const QUESTION_POSEE = 'Question posée';
