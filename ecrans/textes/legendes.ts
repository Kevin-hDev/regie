// Les légendes d'une vidéo : la commune, et celles propres à un réseau.
import { LEGENDE_CARACTERES } from '../plateforme/contrat/bornes.ts';
import { combien, fr } from './francais.ts';

export const COMMUNE = 'Commune à tous les réseaux';
export const CHOISIR = 'Légende ouverte';
export const propre = (reseau: string): string => `${reseau}, la sienne`;
export const CREER = 'Écrire la légende';
export const NOM_DU_FICHIER = 'legende';
export const AUCUNE = "Cette vidéo n'a pas encore de légende. Celle-ci sert à tous les réseaux ; tu pourras en écrire une autre pour l'un d'eux.";
export const contenuDe = (reseau: string): string => `Légende de ${reseau}`;
export const reprendLaCommune = (reseau: string): string => `${reseau} reprend la légende commune. Écris ici pour lui en donner une autre.`;
export const SANS_COMMUNE = "La légende commune n'est pas encore écrite.";
export const REVENIR = 'Reprendre la commune';
export const REVENUE = 'Légende commune reprise';
export const LA_LEGENDE = 'la légende';
export const AJOUTER_CREDITS = 'Ajouter les crédits';
export const CREDITS_AJOUTES = 'Crédits ajoutés';
export const CREDITS_DEJA_LA = 'Les crédits de la musique y sont.';
// Le moteur compte les caractères de la même façon : un émoji en vaut un.
const longueur = (texte: string): number => [...texte].length;
export const tropLongue = (texte: string): boolean => longueur(texte) > LEGENDE_CARACTERES;
export const compte = (texte: string, bornee: boolean): string => fr(`${combien(longueur(texte), 'caractère')}${bornee && tropLongue(texte) ? `, ${LEGENDE_CARACTERES.toLocaleString('fr-FR')} au plus` : ''}`);
