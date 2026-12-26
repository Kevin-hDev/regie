// Ce que garde un navigateur où chaque page a déjà été lue et son explication fermée : l'état de départ des essais.
import { cleExplication } from '../ecrans/coquille/explique.ts';
import { EXPLICATIONS } from '../ecrans/textes/explications.ts';

export const DEJA_LUES = { name: 'regie-preferences', value: JSON.stringify({ version: 1, valeurs: Object.fromEntries(Object.keys(EXPLICATIONS).map((page) => [cleExplication(page), false])) }) };
