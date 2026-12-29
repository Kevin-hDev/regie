// Les onglets de la fenêtre.
import { dit } from '../langue/dire.ts';

export const ONGLETS = dit('Onglets');
export const NOUVEL_ONGLET = dit('Nouvel onglet');
export const OUVRIR_DANS_UN_ONGLET = dit('Ouvrir dans un nouvel onglet');
export const fermerOnglet = (nom: string): string => dit`Fermer l'onglet : ${nom}`;
export const ONGLETS_PLEINS = dit("Vingt onglets sont ouverts, c'est le maximum. Ferme-en un d'abord.");
export const VIDEO_INTROUVABLE = dit('Vidéo introuvable');
