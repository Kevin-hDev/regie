// Les mots de ce qui se pose sur l'image : textes, sous-titres, images par-dessus.
import { dit } from '../langue/dire.ts';
import type { Alignement } from '../plateforme/contrat/Alignement.ts';
import type { Animation } from '../plateforme/contrat/Animation.ts';

export const TEXTES = dit('Textes');
export const SOUS_TITRES = dit('Sous-titres');
export const TEXTE = dit('Texte');
export const TITRE = dit('Titre');
export const PHRASE = dit('Phrase');
export const ETIQUETTE = dit('Étiquette');
export const STYLE_CONTOUR = dit('Contour');
export const SURLIGNE = dit('Surligné');
export const MACHINE = dit('Machine');
/** Écrit en grand dans chaque style : un mot court du jardin. */
export const EXEMPLE = dit('Radis');
export const posCe = (style: string): string => dit`Poser un texte : ${style}`;

export const SOUS_TITRE = dit('Sous-titre');
export const ECRIT_VOIX = dit("Écrit d'après la voix");
export const ECRITS_VOIX = dit("Écrits d'après la voix");
export const ECRIRE = dit('Écrire les sous-titres');
export const EXPLICATION = dit('Régie écoute la voix de ce montage et écrit ce qui est dit, avec le moment de chaque mot.');
export const ECRITURE = dit('Écriture des sous-titres');
export const REFAIRE = dit("Refaire d'après la voix");
export const CORRIGEES = dit('Tu as corrigé des phrases. Que faut-il en faire ?');
export const GARDER = dit('Garder mes corrections');
export const TOUT_REFAIRE = dit('Tout refaire');
export const CHANGER_STYLE = dit('Changer le style');
export const LISTE = dit('Sous-titres du montage');
export const corrigerCette = (texte: string): string => dit`Corriger la phrase « ${texte} »`;
export const retirerCette = (texte: string): string => dit`Retirer la phrase « ${texte} »`;
export const PHRASE_A_CORRIGER = dit('La phrase');
export const RELIRE = dit('Entrée enregistre, Échap abandonne.');

export const POLICE = dit('Police');
export const AJOUTER_POLICE = dit('Ajouter une police…');
export const RETIRER_POLICE = dit('Retirer cette police');
export const TAILLE = dit('Taille');
export const GRAS = dit('Gras');
export const ALIGNEMENT = dit('Alignement');
export const ALIGNEMENTS: Record<Alignement, string> = { gauche: dit('À gauche'), centre: dit('Au centre'), droite: dit('À droite') };
export const COULEUR = dit('Couleur');
export const CODE = dit('Code de la couleur');
export const PASTILLES: Record<string, string> = { '#ffffff': dit('Blanc'), '#1c1c1e': dit('Noir'), '#c2185b': dit('Rose'), '#f2b632': dit('Jaune'), '#1c3a2a': dit('Vert foncé') };
export const couleurDe = (quoi: string, couleur: string): string => dit`${quoi} : ${couleur}`;
export const CONTOUR = dit('Contour du texte');
export const COULEUR_CONTOUR = dit('Couleur du contour');
export const EPAISSEUR = dit('Épaisseur');
export const FOND = dit('Fond');
export const COULEUR_FOND = dit('Couleur du fond');
export const OPACITE_FOND = dit('Opacité du fond');
export const ARRIVEE = dit('Arrivée');
export const DEPART = dit('Départ');
export const ANIMATIONS: Record<Animation, string> = { aucune: dit('Aucune'), fondu: dit('Fondu'), zoom: dit('Zoom'), glisser: dit('Glisser') };
export const HAUTEUR = dit('Hauteur');
export const MOT_PAR_MOT = dit('Mot par mot');
export const VAUT_POUR_TOUS = dit('Le style vaut pour tous les sous-titres.');

export const PAR_DESSUS = dit('Par-dessus');
export const parDessus = (rang: number): string => (rang > 1 ? `${PAR_DESSUS} ${rang}` : PAR_DESSUS);
export const IMAGE_DESSUS = dit('Image par-dessus');
export const POSER_DESSUS = dit('Poser par-dessus');
export const METTRE_DESSUS = dit('Mettre par-dessus');
export const DEVANT = dit('Passer devant');
export const DERRIERE = dit('Passer derrière');

export const PAROLES_DU_MONTAGE = dit('Ces paroles viennent des sous-titres du montage.');
export const CORRIGER_AU_MONTAGE = dit('Les corriger dans le montage');
