// Les légendes d'une vidéo : la commune, et celles propres à un réseau.
import { dit } from '../langue/dire.ts';
import { LEGENDE_CARACTERES } from '../plateforme/contrat/bornes.ts';
import { fr } from './francais.ts';

export const COMMUNE = dit('Commune à tous les réseaux');
export const CHOISIR = dit('Légende ouverte');
export const propre = (reseau: string): string => dit`${reseau}, la sienne`;
export const CREER = dit('Écrire la légende');
export const NOM_DU_FICHIER = 'legende';
export const AUCUNE = dit("Cette vidéo n'a pas encore de légende. Celle-ci sert à tous les réseaux ; tu pourras en écrire une autre pour l'un d'eux.");
export const contenuDe = (reseau: string): string => dit`Légende de ${reseau}`;
export const reprendLaCommune = (reseau: string): string => dit`${reseau} reprend la légende commune. Écris ici pour lui en donner une autre.`;
export const SANS_COMMUNE = dit("La légende commune n'est pas encore écrite.");
export const REVENIR = dit('Reprendre la commune');
export const REVENUE = dit('Légende commune reprise');
export const LA_LEGENDE = dit('la légende');
export const AJOUTER_CREDITS = dit('Ajouter les crédits');
export const CREDITS_AJOUTES = dit('Crédits ajoutés');
export const CREDITS_DEJA_LA = dit('Les crédits de la musique y sont.');
// Le moteur compte les caractères de la même façon : un émoji en vaut un.
const longueur = (texte: string): number => [...texte].length;
export const tropLongue = (texte: string): boolean => longueur(texte) > LEGENDE_CARACTERES;
export const compte = (texte: string, bornee: boolean): string => fr(bornee && tropLongue(texte) ? dit`${longueur(texte)} {0#caractère|caractères}, ${LEGENDE_CARACTERES} au plus` : dit`${longueur(texte)} {0#caractère|caractères}`);
