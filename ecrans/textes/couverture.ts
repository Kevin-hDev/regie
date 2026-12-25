// La couverture d'une vidéo : son image de départ et sa fabrication.
export const IMAGE = 'Couverture';
export const CADRE = 'Le cadre montre ce que la grille du profil affiche.';
export const ENTIERE = "Une image d'un autre format reste entière : son fond est prolongé autour.";
export const DEPOSER = 'Dépose une image ici, ou choisis son départ dessous';
export const DEPARTS = "D'où vient l'image";
export const imageA = (instant: string): string => `L'image à ${instant}`;
export const CHOISIR_FICHIER = 'Choisir un fichier';
export const DE_LA_BIBLIOTHEQUE = 'Image de la bibliothèque';
export const FERMER_BIBLIOTHEQUE = 'Fermer la bibliothèque';
export const IMAGES = 'Images de la bibliothèque';
export const AUCUNE_IMAGE = "La bibliothèque ne contient encore aucune image. Ajoute-en dans Bibliothèque.";
export const CHERCHER_IMAGE = 'Rechercher une image';
export const AUCUN_RESULTAT = 'Aucune image ne correspond.';
export const imageAbsente = (titre: string): string => `${titre} : son fichier manque`;
export const sansApercu = (nom: string): string => `${nom} : son aperçu se montre une fois la couverture fabriquée`;
export const FABRIQUER = 'Fabriquer la couverture';
export const RENONCER = 'Renoncer';
export const FABRIQUEE = 'Couverture fabriquée';
