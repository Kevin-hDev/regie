// Les scripts : des fichiers de texte, à lire et à modifier.
import { fr } from './francais.ts';
import { duree } from './temps.ts';

/** Le débit d'une voix posée. */
const MOTS_PAR_MINUTE = 150;
const MOT = /[\p{L}\p{N}]+(?:['’-][\p{L}\p{N}]+)*/gu;
export const compterMots = (texte: string): number => texte.match(MOT)?.length ?? 0;
export const mesure = (texte: string): string => {
	const mots = compterMots(texte);
	return fr(`${mots.toLocaleString('fr-FR')} ${mots > 1 ? 'mots' : 'mot'}, environ ${duree((mots / MOTS_PAR_MINUTE) * 60)} à voix haute`);
};

export const CHOIX_TEXTE = 'Texte ouvert';
export const contenuDe = (nom: string): string => `Contenu de ${nom}`;
export const ENREGISTRE = 'Enregistré';
export const ENREGISTREMENT = 'Enregistrement…';
export const PAS_ENCORE = 'Pas encore enregistré';
export const REESSAYER_ENREGISTRER = 'Réessayer';
export const LECTURE_SEULE = "Ce fichier a un codage ancien : Régie le montre sans le modifier, pour ne pas l'abîmer. Pour l'écrire ici, enregistre-le en UTF-8 dans un autre programme.";
export const NOUVEAU = 'Nouveau script';
export const AUCUN = 'Aucun script dans ce dossier. Crée-en un avec « Nouveau script », ou pose un fichier .txt ou .md à côté de la vidéo.';
export const NOM = 'Nom du fichier';
export const NOM_PAR_DEFAUT = 'script';
export const CREER = 'Créer';

export const CONFLIT = "Ce texte a changé ailleurs pendant que tu écrivais. Rien n'est écrit : choisis la version à garder.";
export const LA_MIENNE = 'Ta version';
export const DU_DISQUE = 'La version du disque';
export const GARDER_LA_MIENNE = 'Garder la mienne';
export const PRENDRE_DU_DISQUE = 'Prendre celle du disque';
export const MISE_DE_COTE = 'Ta version mise de côté est gardée ici.';
export const REPRENDRE_LA_MIENNE = 'La reprendre';
export const OUBLIER = 'La jeter';
export const JETEE = 'Version mise de côté jetée';

export const VERSIONS = 'Versions gardées';
export const AUCUNE_VERSION = 'Aucune version gardée pour le moment';
export const versionDu = (quand: string): string => `Version du ${quand}`;
export const REPRENDRE_VERSION = 'Reprendre cette version';
export const FERMER = 'Fermer';
export const VERSION_REPRISE = 'Version reprise';
