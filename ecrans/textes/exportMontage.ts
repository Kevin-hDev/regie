// Les mots de l'export d'un montage : son bouton, sa feuille, et l'avis de fin.
import { dit } from '../langue/dire.ts';
import type { QualiteExport } from '../plateforme/contrat/QualiteExport.ts';
import type { TailleExport } from '../plateforme/contrat/TailleExport.ts';
import { TITRES } from './ecrans.ts';
import { horloge, poids } from './temps.ts';

export const EXPORTER = dit('Exporter');
export const SANS_PLAN = dit("Ajoute au moins un plan avant d'exporter.");

export const NOM = dit('Nom');
export const SANS_NOM = dit('Donne un nom à la vidéo.');
export const enregistreSous = (fichier: string): string => dit`Régie l'enregistre sous « ${fichier} ».`;
export const dejaLa = (fichier: string): string => dit`« ${fichier} » est déjà là. Si c'est la version d'avant de ce montage, Régie la remplace. Sinon, elle ajoute un numéro au nom.`;
export const TAILLE = dit('Taille');
export const TAILLES: Record<TailleExport, string> = { '720p': '720p', '1080p': '1080p', '4k': '4K' };
export const QUALITE = dit('Qualité');
export const QUALITES: Record<QualiteExport, string> = { legere: dit('Légère¦export'), conseillee: dit('Conseillée'), elevee: dit('Élevée') };
export const FICHIER = dit('Fichier');
export const VIDEO_MP4 = dit('Vidéo MP4');
export const RANGER = dit`Ranger dans « ${TITRES.finir} »`;
export const dureeEtCadre = (dureeS: number, largeur: number, hauteur: number): string => `${horloge(dureeS)}, ${largeur} × ${hauteur}`;
export const environ = (octets: number): string => dit`Environ ${poids(octets)}`;
export const CONTINUER = dit("Tu peux continuer à monter pendant l'export : la vidéo garde le montage tel qu'il est maintenant.");

export const pistesCoupees = (noms: string[]): string => dit`Son coupé, absent de la vidéo : ${noms.join(', ')}.`;
export const depasse = (noms: string[]): string => (noms.length === 1 ? dit`« ${noms[0]} » dépasse la dernière image : la suite ne sera pas dans la vidéo.` : dit`${noms.length} sons dépassent la dernière image : la suite ne sera pas dans la vidéo.`);
/** Les mots du moteur, qui refuserait. */
export const manque = (nom: string): string => dit`Il manque « ${nom} ». Retrouve-le dans le montage, puis exporte.`;
export const enLigne = (nom: string): string => dit`« ${nom} » est resté en ligne. Télécharge-le sur cet ordinateur, puis exporte.`;

export const pret = (fichier: string): string => dit`${fichier} est prêt`;
export const VIDEO_PRETE = dit('Ta vidéo est prête.');
export const VOIR = dit('Voir la vidéo');
export const SOUS_TITRES_A_PART = dit('Sous-titres à part (.srt)');
