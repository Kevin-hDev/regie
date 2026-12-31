// Les mots du volet de réglages d'un montage, et de ce qui se pose sur l'image.
import { dit } from '../langue/dire.ts';
import type { Bord } from '../montage/cadrer.ts';
import type { Fond } from '../plateforme/contrat/Fond.ts';
import type { ModeCadrage } from '../plateforme/contrat/ModeCadrage.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { nombre } from './controle.ts';

export const REGLAGES = dit('Réglages');
export const CE_MONTAGE = dit('Ce montage');
export const RIEN_DE_CHOISI = dit('Rien de choisi');
export const elementsChoisis = (nombre: number): string => dit`${nombre} {0#élément choisi|éléments choisis}`;
export const POUR_TOUS = dit('Gestes communs');
export const VIDEO = dit('Vidéo');
export const PHOTO = dit('Photo');
export const SORTES: Record<Exclude<Rayon, 'image'>, string> = { voix: dit('Voix'), musique: dit('Musique'), bruitage: dit('Bruitage') };

export const QUOI_REGLER = dit('Ce qui se règle');
export const IMAGE = dit('Image');
export const SON = dit('Son');

export const CADRAGE = dit('Cadrage');
export const MODES: Record<ModeCadrage, string> = { remplir: dit('Remplir'), tout_montrer: dit('Tout montrer') };
export const ZOOM = dit('Zoom');
export const ROTATION = dit('Rotation');
export const EN_LARGEUR = dit('Gauche-droite');
export const EN_HAUTEUR = dit('Haut-bas');
export const OPACITE = dit('Opacité');
export const RECADRER = dit('Recadrer');
export const RETOURNER = dit('Retourner');
export const BORDS: Record<Bord, string> = { gauche: dit('Bord gauche'), droite: dit('Bord droit'), haut: dit('Bord du haut'), bas: dit('Bord du bas') };
export const pourCent = (part: number): string => dit`${nombre(Math.round(part * 100))} %`;
export const degres = (rotation: number): string => `${nombre(Math.round(rotation))}°`;

export const SANS_SON = dit("Ce plan n'a pas de son.");
export const PISTE_COUPEE = dit('Le son de cette piste est coupé.');
export const COMPTE_COMME_VOIX = dit('Compte comme une voix');
export const BAISSER = dit('Baisser sous la voix');
export const DE_COMBIEN = dit('De combien');

export const FORMAT = dit('Format');
export const CADENCE = dit('Images par seconde');
export const FOND = dit('Fond');
export const FONDS: Record<Fond, string> = { noir: dit('Noir'), blanc: dit('Blanc') };

export const ZONES = dit('Zones cachées par les applis');
export const AUCUNE_ZONE = dit('Aucune');
/** Dite après « Zones cachées par les applis : ». */
export const ZONES_DEBOUT = dit('Régie ne les connaît que pour le format 9:16');
