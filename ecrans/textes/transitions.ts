// Les mots des transitions, du mouvement, des couleurs et de la vitesse d'un plan.
import { dit } from '../langue/dire.ts';
import type { SorteTransition } from '../plateforme/contrat/SorteTransition.ts';

export const TRANSITIONS = dit('Transitions');
export const TRANSITION = dit('Transition');
export const SORTE = dit('Sorte');
export const DUREE = dit('Durée');
export const METTRE_PARTOUT = dit('Mettre partout');
export const RETIRER_TRANSITION = dit('Retirer');
export const NOMS_TRANSITIONS: Record<SorteTransition, string> = { fondu: dit('Fondu'), glisser: dit('Glisser'), volet: dit('Volet'), zoom: dit('Zoom'), flou: dit('Flou'), cercle: dit('Cercle') };
export const DEUX_PLANS = dit('Une transition va entre deux plans : ajoute un deuxième plan, ou coupe celui-ci.');
export const transitionA = (nom: string, a: string): string => dit`Transition ${nom} à ${a}`;
export const plusCourte = (dure: string, suivant: boolean): string => (suivant ? dit`Dure ${dure} : le plan suivant est plus court` : dit`Dure ${dure} : ce plan est plus court`);

export const VITESSE_ONGLET = dit('Vitesse');
export const VITESSES = dit('Vitesses courantes');
export const HAUTEUR_VOIX = dit('Garder la hauteur de la voix');
export const PHOTO_SANS_VITESSE = dit("Une photo n'a pas de vitesse.");

export const MOUVEMENT = dit('Mouvement');
export const AUCUN = dit('Aucun');
export const AVANT = dit('Avant');
export const ARRIERE = dit('Arrière');
export const FORCE = dit('Force¦mouvement');
export const COULEURS = dit('Couleurs');
export const LUMIERE = dit('Lumière');
export const CONTRASTE = dit('Contraste');
export const SATURATION = dit('Saturation');
export const REMETTRE = dit('Remettre à zéro');
