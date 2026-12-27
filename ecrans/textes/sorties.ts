// Les mots des sorties : prévues, passées, en ligne.
import { dit } from '../langue/dire.ts';
import type { EtatSortie } from '../donnees/sorties.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { RESEAUX } from './francais.ts';
import { moment } from './temps.ts';

export const ETATS: Record<EtatSortie, string> = { prevue: dit('Prévue'), a_confirmer: dit('Heure passée, à confirmer'), en_ligne: dit('En ligne') };
export const nomsReseaux = (reseaux: Reseau[]): string => reseaux.map((reseau) => RESEAUX[reseau]).join(dit(', '));
export const nombreSorties = (nombre: number): string => (nombre === 0 ? dit('aucune sortie') : dit`${nombre} {0#sortie|sorties}`);

// Poser au calendrier
export const POSER = dit('Poser une vidéo');
export const CHOISIR_VIDEO = dit('Quelle vidéo sort ?');
export const VIDEOS_A_POSER = dit('Vidéos à poser');
export const CHANGER_VIDEO = dit('Changer de vidéo');
export const PLANIFIER = dit('Planifier');
export const PLANIFIER_LA_SORTIE = dit('Planifier la sortie');
export const DEPLACER = dit('Déplacer');
export const DEPLACER_LA_SORTIE = dit('Déplacer la sortie');
export const METTRE_AU_CALENDRIER = dit('Mettre au calendrier');
export const RETIRER_DU_CALENDRIER = dit('Retirer du calendrier');
export const SUR_QUELS_RESEAUX = dit('Sur quels réseaux ?');
export const AUTRES_RESEAUX = dit('Autres réseaux');
export const LES_RESEAUX = dit('Réseaux');
export const JOUR = dit('Jour');
export const SANS_RESEAU = dit('Choisis au moins un réseau.');
export const HEURE_PASSEE = dit("Cette heure est déjà passée : Régie te demandera tout de suite si la vidéo est en ligne.");
export const dejaEnLigne = (reseaux: Reseau[]): string => dit`Déjà en ligne : ${nomsReseaux(reseaux)}.`;
export const dejaPrevue = (nom: string, le: string, maintenant: number): string => dit`${nom}, prévue ${moment(le, maintenant)}`;

// Dire qu'elle est en ligne
export const EST_ELLE_EN_LIGNE = dit('Est-elle en ligne ?');
export const OUI = dit('Oui, elle est en ligne');
export const ELLE_EST_EN_LIGNE = dit('Elle est en ligne');
export const DEJA_EN_LIGNE = dit('Déjà en ligne¦réseau');
export const DIRE_EN_LIGNE = dit('La vidéo est en ligne');
export const NOTER = dit('Noter');
export const SORTIE_LE = dit('Sortie le');
export const CORRIGER = dit('Corriger');
export const corrigerSur = (nom: string): string => dit`Corriger la sortie sur ${nom}`;
export const PAS_EN_LIGNE = dit("Elle n'est pas en ligne");
export const lienSur = (nom: string): string => dit`Lien sur ${nom} (facultatif)`;
export const LIEN_EXEMPLE = 'https://';
export const LIEN_FAUX = dit("Ce lien ne commence pas par https://, ou contient un espace. Copie l'adresse de la vidéo depuis le réseau.");
export const FUTUR = dit("Cette heure n'est pas encore passée. Pour une sortie à venir, sers-toi de « Planifier ».");

// Dans l'onglet Sorties
export const AIDE = dit("Choisis le jour et l'heure où cette vidéo doit sortir. Régie ne publie rien elle-même : l'heure venue, elle te demande si la vidéo est en ligne.");
export const prevueLe = (le: string, maintenant: number): string => dit`Prévue ${moment(le, maintenant)}`;
export const enLigneLe = (le: string, maintenant: number): string => dit`En ligne depuis ${moment(le, maintenant)}`;
export const etaitPrevue = (le: string, maintenant: number): string => dit`Elle était prévue ${moment(le, maintenant)}.`;
export const SANS_LIEN = dit("Le lien n'est pas noté.");
export const OUVRIR_LIEN = dit('Ouvrir');
export const COPIER_LIEN = dit('Copier le lien');
export const TOUT_EST_EN_LIGNE = dit('Tout ce qui était prévu est en ligne.');
export const CLASSER_EN_LIGNE = dit('Classer en ligne');

// Ce qui vient d'être fait
export const prevue = (le: string, maintenant: number): string => dit`Sortie prévue ${moment(le, maintenant)}.`;
export const RETIREE = dit('Sortie retirée du calendrier.');
export const notee = (reseaux: Reseau[]): string => dit`C'est noté : en ligne sur ${nomsReseaux(reseaux)}.`;
export const DEDITE = dit("C'est noté : elle n'est pas en ligne.");
