// Les scripts : des fichiers de texte, à lire et à modifier.
import { dit } from '../langue/dire.ts';
import { fr } from './francais.ts';
import { duree } from './temps.ts';

/** Le débit d'une voix posée. Le chinois ne sépare pas ses mots : il se compte en caractères. */
const MOTS_PAR_MINUTE = 150;
const CARACTERES_PAR_MINUTE = 250;
const CHINOIS = /\p{Script=Han}/gu;
const MOT = /[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu;
const combien = (texte: string, motif: RegExp): number => texte.match(motif)?.length ?? 0;
/** Les mots d'un texte, et le temps de les dire, en secondes. */
export const compter = (texte: string): { mots: number; secondes: number } => {
	const caracteres = combien(texte, CHINOIS);
	const mots = combien(texte.replace(CHINOIS, ' '), MOT);
	return { mots: mots + caracteres, secondes: (mots / MOTS_PAR_MINUTE + caracteres / CARACTERES_PAR_MINUTE) * 60 };
};
export const mesure = (texte: string): string => {
	const { mots, secondes } = compter(texte);
	return fr(dit`${mots} {0#mot|mots}, environ ${duree(secondes)} à voix haute`);
};

export const CHOIX_TEXTE = dit('Texte ouvert');
export const contenuDe = (nom: string): string => dit`Contenu de ${nom}`;
export const ENREGISTRE = dit('Enregistré');
export const ENREGISTREMENT = dit('Enregistrement…');
export const PAS_ENCORE = dit('Pas encore enregistré');
export const REESSAYER_ENREGISTRER = dit('Réessayer');
export const LECTURE_SEULE = dit("Ce fichier a un codage ancien : Régie le montre sans le modifier, pour ne pas l'abîmer. Pour l'écrire ici, enregistre-le en UTF-8 dans un autre programme.");
export const NOUVEAU = dit('Nouveau script');
export const AUCUN = dit('Aucun script dans ce dossier. Crée-en un avec « Nouveau script », ou pose un fichier .txt ou .md à côté de la vidéo.');
export const NOM = dit('Nom du fichier');
export const NOM_PAR_DEFAUT = 'script';
export const CREER = dit('Créer');

export const CONFLIT = dit("Ce texte a changé ailleurs pendant que tu écrivais. Rien n'est écrit : choisis la version à garder.");
export const LA_MIENNE = dit('Ta version');
export const DU_DISQUE = dit('La version du disque');
export const GARDER_LA_MIENNE = dit('Garder la mienne');
export const PRENDRE_DU_DISQUE = dit('Prendre celle du disque');
export const MISE_DE_COTE = dit('Ta version mise de côté est gardée ici.');
export const REPRENDRE_LA_MIENNE = dit('La reprendre');
export const OUBLIER = dit('La jeter');
export const JETEE = dit('Version mise de côté jetée');

export const VERSIONS = dit('Versions gardées');
export const AUCUNE_VERSION = dit('Aucune version gardée pour le moment');
export const versionDu = (quand: string): string => dit`Version du ${quand}`;
export const REPRENDRE_VERSION = dit('Reprendre cette version');
export const VERSION_REPRISE = dit('Version reprise');
