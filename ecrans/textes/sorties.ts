// Les mots des sorties : prévues, passées, en ligne.
import type { EtatSortie } from '../donnees/sorties.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { RESEAUX, combien } from './francais.ts';
import { moment } from './temps.ts';

export const ETATS: Record<EtatSortie, string> = { prevue: 'Prévue', a_confirmer: 'Heure passée, à confirmer', en_ligne: 'En ligne' };
export const nomsReseaux = (reseaux: Reseau[]): string => reseaux.map((reseau) => RESEAUX[reseau]).join(', ');
export const nombreSorties = (nombre: number): string => combien(nombre, 'sortie', 'sorties', 'aucune sortie');

// Poser au calendrier
export const POSER = 'Poser une vidéo';
export const CHOISIR_VIDEO = 'Quelle vidéo sort ?';
export const VIDEOS_A_POSER = 'Vidéos à poser';
export const CHANGER_VIDEO = 'Changer de vidéo';
export const PLANIFIER = 'Planifier';
export const PLANIFIER_LA_SORTIE = 'Planifier la sortie';
export const DEPLACER = 'Déplacer';
export const DEPLACER_LA_SORTIE = 'Déplacer la sortie';
export const METTRE_AU_CALENDRIER = 'Mettre au calendrier';
export const RETIRER_DU_CALENDRIER = 'Retirer du calendrier';
export const SUR_QUELS_RESEAUX = 'Sur quels réseaux ?';
export const AUTRES_RESEAUX = 'Autres réseaux';
export const LES_RESEAUX = 'Réseaux';
export const JOUR = 'Jour';
export const SANS_RESEAU = 'Choisis au moins un réseau.';
export const HEURE_PASSEE = "Cette heure est déjà passée : Régie te demandera tout de suite si la vidéo est en ligne.";
export const dejaEnLigne = (reseaux: Reseau[]): string => `Déjà en ligne : ${nomsReseaux(reseaux)}.`;
export const dejaPrevue = (nom: string, le: string, maintenant: number): string => `${nom}, prévue ${moment(le, maintenant)}`;

// Dire qu'elle est en ligne
export const EST_ELLE_EN_LIGNE = 'Est-elle en ligne ?';
export const OUI = 'Oui, elle est en ligne';
export const ELLE_EST_EN_LIGNE = 'Elle est en ligne';
export const DEJA_EN_LIGNE = 'Déjà en ligne';
export const DIRE_EN_LIGNE = 'La vidéo est en ligne';
export const NOTER = 'Noter';
export const SORTIE_LE = 'Sortie le';
export const CORRIGER = 'Corriger';
export const corrigerSur = (nom: string): string => `Corriger la sortie sur ${nom}`;
export const PAS_EN_LIGNE = "Elle n'est pas en ligne";
export const lienSur = (nom: string): string => `Lien sur ${nom} (facultatif)`;
export const LIEN_EXEMPLE = 'https://';
export const LIEN_FAUX = "Ce lien ne commence pas par https://, ou contient un espace. Copie l'adresse de la vidéo depuis le réseau.";
export const FUTUR = "Cette heure n'est pas encore passée. Pour une sortie à venir, sers-toi de « Planifier ».";

// Dans l'onglet Sorties
export const AIDE = "Choisis le jour et l'heure où cette vidéo doit sortir. Régie ne publie rien elle-même : l'heure venue, elle te demande si la vidéo est en ligne.";
export const prevueLe = (le: string, maintenant: number): string => `Prévue ${moment(le, maintenant)}`;
export const enLigneLe = (le: string, maintenant: number): string => `En ligne depuis ${moment(le, maintenant)}`;
export const etaitPrevue = (le: string, maintenant: number): string => `Elle était prévue ${moment(le, maintenant)}.`;
export const SANS_LIEN = "Le lien n'est pas noté.";
export const OUVRIR_LIEN = 'Ouvrir';
export const COPIER_LIEN = 'Copier le lien';
export const TOUT_EST_EN_LIGNE = 'Tout ce qui était prévu est en ligne.';
export const CLASSER_EN_LIGNE = 'Classer en ligne';

// Ce qui vient d'être fait
export const prevue = (le: string, maintenant: number): string => `Sortie prévue ${moment(le, maintenant)}.`;
export const RETIREE = 'Sortie retirée du calendrier.';
export const notee = (reseaux: Reseau[]): string => `C'est noté : en ligne sur ${nomsReseaux(reseaux)}.`;
export const DEDITE = "C'est noté : elle n'est pas en ligne.";
/** Le premier réseau est passé, le suivant est refusé. */
export const noteeEnPartie = (reseaux: Reseau[], cause: string): string => `${notee(reseaux)} Pour la suite : ${cause}`;
