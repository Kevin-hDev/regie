// Ce que l'accueil dit d'une IA qui a travaillé pendant l'absence de l'utilisateur.
import { dit } from '../langue/dire.ts';

export const ELLE_DEMANDE = dit('Ton IA te demande');
export const ELLE_A_FAIT = dit('Ce que ton IA a fait');
export const nombreQuestions = (nombre: number): string => dit`${nombre} {0#question|questions}`;
export const REPONSE = dit('Ta réponse');
export const REPONDRE = dit('Répondre');
export const AUTRE_REPONSE = dit('Autre réponse');
export const LAISSE_TOMBER = dit('Laisse tomber');
export const NOTEE = dit('Réponse notée. Ton IA la lira à son prochain passage.');
/** Le nom que le moteur donne à cette action : la question se lit juste au-dessus. */
export const QUESTION_POSEE = dit('Question posée');
