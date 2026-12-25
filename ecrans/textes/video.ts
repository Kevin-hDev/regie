// L'écran d'une vidéo : lecteur, en-tête, fichiers.
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import type { Role } from '../plateforme/contrat/Role.ts';
import { PIECES } from './videos.ts';

export const ONGLETS = { retours: 'Retours', script: 'Script', fichiers: 'Fichiers' } as const;
export const VOLETS = 'Volets';
export const INSPECTEUR = 'Détails de la vidéo';
export const LARGEUR_VOLET = 'Largeur du volet de droite';
export const AUCUNE_VIDEO = "Cette vidéo n'est plus dans Régie. Elle a peut-être été retirée.";
export const VOIR_TOUTES = 'Voir toutes les vidéos';

export const LECTEUR = 'Lecteur';
export const VIDEO = 'Vidéo';
export const COMMANDES = 'Commandes de lecture';
export const DEBUT = 'Revenir au début';
export const IMAGE_PRECEDENTE = 'Image précédente';
export const IMAGE_SUIVANTE = 'Image suivante';
export const LIRE = 'Lire';
export const PAUSE = 'Pause';
export const ESPACE = 'Espace';
export const LECTURE_REFUSEE = "La lecture n'a pas démarré. Appuie sur le bouton Lire.";
export const COUPER_SON = 'Couper le son';
export const REMETTRE_SON = 'Remettre le son';
export const PLEIN_ECRAN = 'Plein écran';
export const SANS_PLEIN_ECRAN = "Le plein écran n'est pas permis ici.";
export const VITESSE_TITRE = 'Vitesse de lecture';
export const vitesse = (valeur: number): string => `Vitesse : ${String(valeur).replace('.', ',')}`;
export const SON_SEUL = 'Son seul';
export const PISTES = 'Pistes';
export const PISTE_IMAGE = 'Image';
export const INSTANT = 'Instant de la vidéo';
export const SANS_APERCU = "Pas d'aperçu pour ce fichier";

export const ILLISIBLE = 'Ce fichier ne se lit pas ici. Régie peut en préparer une copie pour la lecture, sans toucher à ton fichier.';
export const PREPARER = 'Préparer une copie de lecture';
export const REESSAYER_LECTURE = 'Réessayer la lecture';
export const ATTENTE_COPIE = 'La copie attend son tour…';
export const copieEnCours = (part: number): string => `Préparation de la copie : ${Math.round(part * 100)} %`;
export const ARRETER = 'Arrêter';
export const COPIE_ARRETEE = 'La préparation a été arrêtée.';

export const RENOMMER = 'Changer le titre';
export const TITRE = 'Titre de la vidéo';
export const ETAPE = 'Étape';
export const TITRE_CHANGE = 'Titre changé';
export const PRECEDENTE = 'Vidéo précédente';
export const SUIVANTE = 'Vidéo suivante';
export const ilManque = (quoi: Exigence[]): string => `Il manque : ${quoi.map((un) => PIECES[un]).join(', ')}`;

export const ROLES: Record<Role, string> = { regarder: 'À regarder', finale: 'Version finale', couverture: 'Couverture', script: 'Script', legende: 'Légende' };
export const FICHIER_REGARDE = 'Fichier regardé';
export const REGARDER = 'Regarder celui-ci';
export const LAISSER_CHOISIR = 'Laisser Régie choisir';
export const CHOIX_FAIT = 'Fichier choisi par toi';
export const CHOIX_NOTE = 'Choix du fichier noté';
export const ROLE_CHANGE = 'Rôle du fichier changé';
export const LISTE_FICHIERS = 'Fichiers du dossier';
export const AUCUN_FICHIER = "Ce dossier n'a pas de fichier. Mets-en un avec le Finder ou l'Explorateur.";
export const TROP_DE_FICHIERS = 'Ce dossier a trop de fichiers pour tous les montrer ici.';
export const actionsSur = (nom: string): string => `Actions sur ${nom}`;
export const ROLES_TITRE = 'Rôle de ce fichier';
export const montrerDans = (mac: boolean): string => (mac ? 'Montrer dans le Finder' : "Montrer dans l'Explorateur");
