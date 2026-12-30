// Les mots de l'export d'un montage : son bouton, sa feuille, et l'avis de fin.
import { dit } from '../langue/dire.ts';
import type { FormatExport } from '../plateforme/contrat/FormatExport.ts';
import type { QualiteExport } from '../plateforme/contrat/QualiteExport.ts';
import type { TailleExport } from '../plateforme/contrat/TailleExport.ts';
import { TITRES } from './ecrans.ts';
import { horloge, poids } from './temps.ts';

export const EXPORTER = dit('Exporter');
export const SANS_RIEN = dit("Ajoute une image, une vidéo ou un son avant d'exporter.");

export const NOM = dit('Nom');
export const SANS_NOM = dit('Donne un nom à la vidéo.');
export const SON_SANS_NOM = dit('Donne un nom au son.');
export const enregistreSous = (fichier: string): string => dit`Régie l'enregistre sous « ${fichier} ».`;
export const enregistreAilleurs = (fichier: string): string => dit`Dans ce dossier, Régie l'enregistre sous « ${fichier} » sans rien remplacer : un numéro s'ajoute au nom si besoin.`;
export const dejaLa = (fichier: string): string => dit`« ${fichier} » est déjà là. Si c'est la version d'avant de ce montage, Régie la remplace. Sinon, elle ajoute un numéro au nom.`;
export const sonDejaLa = (fichier: string): string => dit`« ${fichier} » est déjà là. Régie le garde et ajoute un numéro au nom du nouveau.`;
export const DOSSIER = dit('Dossier');
export const CHANGER_DE_DOSSIER = dit('Changer…');
export const REMETTRE_LE_DOSSIER = dit('Remettre');
export const GARDEE_AUSSI = dit('Régie en garde aussi une dans le dossier de la vidéo, pour la suite.');
export const TAILLE = dit('Taille');
export const TAILLES: Record<TailleExport, string> = { '720p': '720p', '1080p': '1080p', '4k': '4K' };
export const QUALITE = dit('Qualité');
export const QUALITES: Record<QualiteExport, string> = { legere: dit('Légère¦export'), conseillee: dit('Conseillée'), elevee: dit('Élevée') };
export const FICHIER = dit('Fichier');
export const FICHIERS: Record<FormatExport, string> = { video: dit('Vidéo MP4'), m4a: dit('Son M4A'), wav: dit('Son WAV') };
export const RANGER = dit`Ranger dans « ${TITRES.finir} »`;
export const dureeEtCadre = (dureeS: number, largeur: number, hauteur: number): string => `${horloge(dureeS)}, ${largeur} × ${hauteur}`;
export const environ = (octets: number): string => dit`Environ ${poids(octets)}`;
export const CONTINUER = dit("Tu peux continuer à monter pendant l'export : la vidéo garde le montage tel qu'il est maintenant.");
export const CONTINUER_SON = dit("Tu peux continuer à monter pendant l'export : le son garde le montage tel qu'il est maintenant.");

export const pistesCoupees = (noms: string[]): string => dit`Son coupé, absent de la vidéo : ${noms.join(', ')}.`;
export const absentDuSon = (noms: string[]): string => dit`Son coupé, absent du fichier : ${noms.join(', ')}.`;
export const fondNoirDes = (instant: string): string => dit`Aucune image à partir de ${instant} : la fin sera sur fond noir.`;
export const SANS_IMAGE = dit('Aucune image dans ce montage : la vidéo sera sur fond noir.');
/** Les mots du moteur, qui refuserait. */
export const AUCUN_SON = dit("Il n'y a aucun son à exporter dans ce montage. Ajoute une voix, une musique ou un bruitage, ou exporte la vidéo.");
export const manque = (nom: string): string => dit`Il manque « ${nom} ». Retrouve-le dans le montage, puis exporte.`;
export const enLigne = (nom: string): string => dit`« ${nom} » est resté en ligne. Télécharge-le sur cet ordinateur, puis exporte.`;

export const pret = (fichier: string): string => dit`${fichier} est prêt`;
export const pretSansCopie = (fichier: string, raison: string): string => dit`${fichier} est prêt, mais pas sa copie dans le dossier choisi. ${raison}`;
export const pretAvecSouci = (fichier: string, souci: string): string => dit`${fichier} est prêt. ${souci}`;
export const VIDEO_PRETE = dit('Ta vidéo est prête.');
export const SON_PRET = dit('Ton son est prêt.');
export const VOIR = dit('Voir la vidéo');
export const SOUS_TITRES_A_PART = dit('Sous-titres à part (.srt)');
