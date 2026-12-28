// Les catégories des réglages, le thème et la taille du texte.
import { dit } from '../langue/dire.ts';
import type { Theme } from '../plateforme/contrat/Theme.ts';
import { fr } from './francais.ts';

export const CATEGORIE = dit('Catégorie de réglages');
export const GENERAL = dit('Général¦catégorie de réglages');
export const APPARENCE = dit('Apparence');
export const DOSSIERS = dit('Dossiers¦catégorie de réglages');
export const COMPTES = dit('Comptes¦catégorie de réglages');
export const VIDEOS = dit('Vidéos¦catégorie de réglages');
export const CONNEXIONS = dit('Connexions');
export const PAS_DANS_L_EXEMPLE = dit("Metricool et Fewchat se connectent dans ton dossier de Régie, pas dans l'exemple.");
export const IA = dit('IA');
export const HISTORIQUE_ET_VERSION = dit('Historique et version');

export const THEME = dit('Thème');
export const THEMES: [Theme, string][] = [['sombre', dit('Sombre')], ['clair', dit('Clair')], ['comme_l_ordinateur', dit("Comme l'ordinateur")]];

export const TAILLE_TEXTE = dit('Taille du texte');
export const TAILLE_AIDE = dit('Elle agrandit ou réduit tout ce que montre la fenêtre. Au clavier : Cmd ou Ctrl avec +, − ou 0.');
export const PLUS_PETIT = dit('Plus petit');
export const PLUS_GRAND = dit('Plus grand');
export const TAILLE_NORMALE = dit('Taille normale');
export const FENETRE_ETROITE = dit('Pour agrandir encore, élargis la fenêtre.');
export const pourCent = (palier: number): string => fr(dit`${palier} %`);
