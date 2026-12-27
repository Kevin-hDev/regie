// La couverture d'une vidéo : son image de départ et sa fabrication.
import { dit } from '../langue/dire.ts';

export const IMAGE = dit('Couverture');
export const CADRE = dit('Le cadre montre ce que la grille du profil affiche.');
export const ENTIERE = dit("Une image d'un autre format reste entière : son fond est prolongé autour.");
export const DEPOSER = dit('Dépose une image ici, ou choisis son départ dessous');
export const DEPARTS = dit("D'où vient l'image");
export const imageA = (instant: string): string => dit`L'image à ${instant}`;
export const CHOISIR_FICHIER = dit('Choisir un fichier');
export const DE_LA_BIBLIOTHEQUE = dit('Image de la bibliothèque');
export const FERMER_BIBLIOTHEQUE = dit('Fermer la bibliothèque');
export const IMAGES = dit('Images de la bibliothèque');
export const AUCUNE_IMAGE = dit("La bibliothèque ne contient encore aucune image. Ajoute-en dans la page Images.");
export const CHERCHER_IMAGE = dit('Rechercher une image');
export const AUCUN_RESULTAT = dit('Aucune image ne correspond.');
export const imageAbsente = (titre: string): string => dit`${titre} : son fichier manque`;
export const sansApercu = (nom: string): string => dit`${nom} : son aperçu se montre une fois la couverture fabriquée`;
export const FABRIQUER = dit('Fabriquer la couverture');
export const FABRIQUEE = dit('Couverture fabriquée');
