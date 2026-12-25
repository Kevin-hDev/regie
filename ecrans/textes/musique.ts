// La musique d'une vidéo : ses pistes, sa bibliothèque, ses réglages et sa pose.
import { PARTIES_MAX, PISTES_MAX, POINTS_VOLUME_MAX } from '../plateforme/contrat/bornes.ts';
import type { ChoixMusique } from '../plateforme/contrat/ChoixMusique.ts';
import type { EtatPose } from '../plateforme/contrat/EtatPose.ts';
import type { GesteMusique } from '../plateforme/contrat/GesteMusique.ts';
import { duree } from './temps.ts';

const nombre = (valeur: number, decimales: number): string => valeur.toLocaleString('fr-FR', { minimumFractionDigits: decimales, maximumFractionDigits: decimales }).replace('-', '−');
export const db = (niveau: number): string => `${niveau > 0 ? '+' : ''}${nombre(niveau, niveau % 1 === 0 ? 0 : 1)} dB`;
export const fois = (vitesse: number): string => `× ${nombre(vitesse, 2)}`;

export const EMPECHEMENTS = {
	trop_de_pistes: `Une vidéo a ${PISTES_MAX} pistes de musique au plus. Retire un morceau, ou pose celui-ci à un endroit libre.`,
	trop_de_morceaux: `Une vidéo a ${PARTIES_MAX} morceaux au plus. Retire-en un d'abord.`,
	hors_du_morceau: 'Mets le trait sur le morceau choisi : clique sur la règle.',
	dans_un_fondu: 'Ici, le son monte ou descend : coupe un peu avant ou un peu après.',
};
export const ailleurs = (piste: number): string => `Deux morceaux ne se recouvrent pas en entier dans la même piste : celui-ci est dans la piste ${piste}.`;
export const REVENU = 'La musique est revenue comme avant.';

/** Ce qui vient d'être fait à la musique. */
export const GESTES: Record<GesteMusique, string> = {
	ajouter: 'Musique ajoutée', remplacer: 'Morceau remplacé', retirer: 'Morceau retiré', deplacer: 'Morceau déplacé', raccourcir: 'Durée du morceau changée', couper: 'Morceau coupé', volume: 'Volume changé',
	fondu: 'Fondu changé', vitesse: 'Vitesse changée', hauteur: 'Hauteur du son changée', silence: 'Son de la piste changé', reprendre: 'Réglages repris',
};
export const TOUT_EFFACE = 'Musique effacée';
export const CHOIX_NOTE = 'Choix de la musique noté';

export const CHOIX: Record<Exclude<ChoixMusique, 'a_choisir' | 'ici'>, string> = { dans_le_reseau: "S'ajoute dans l'application", deja_dedans: 'Déjà dans la vidéo', sans: 'Pas de musique' };
export const CHOIX_TITRE = 'Musique de cette vidéo';
export const RAIL: Record<ChoixMusique, string> = { a_choisir: 'Musique à choisir', ici: 'Musique à choisir', dans_le_reseau: "Musique dans l'application", deja_dedans: 'Déjà dans la vidéo', sans: 'Pas de musique' };

export const BIBLIOTHEQUE = 'Bibliothèque';
export const RECHERCHER = 'Rechercher un morceau';
export const AUCUN = 'Aucun morceau ne correspond.';
export const VIDE = 'La bibliothèque ne contient encore aucun son. Ajoute tes musiques et tes bruitages dans Bibliothèque.';
export const ILLISIBLE = 'Ce morceau ne se lit pas ici.';
export const SANS_FICHIER = 'Fichier manquant';
export const INTROUVABLE = 'Morceau introuvable';
export const ecouter = (titre: string, joue: boolean): string => `${joue ? 'Arrêter' : 'Écouter'} « ${titre} »`;
export const ajouterTitre = (titre: string): string => `Ajouter « ${titre} » à la vidéo`;
export const mettreALaPlace = (titre: string, avant: string): string => `Mettre « ${titre} » à la place de « ${avant} »`;
export const dejaDedans = (titre: string): string => `« ${titre} » est dans la vidéo`;
export const DANS_LE_RESEAU = "La musique s'ajoute dans l'application du réseau, au moment de publier.";
export const DESIGNER = 'Coche les morceaux que tu entends dans la vidéo : Régie prépare leurs crédits.';

export const RETOUR = 'Retour';
export const RETOUR_LISTE = 'Retour à la liste des musiques';
export const REMPLACER = 'Remplacer';
export const choisirRemplacant = (titre: string): string => `Choisis le morceau qui remplace « ${titre} ».`;
export const ANNULER_REMPLACEMENT = 'Annuler le remplacement';
export const VOLUME = 'Volume';
export const FONDU_DEBUT = 'Fondu de début';
export const FONDU_FIN = 'Fondu de fin';
export const VITESSE = 'Vitesse';
export const HAUTEUR = 'Garder la hauteur du son';
export const PLACE = 'Place';
export const DUREE = 'Durée';
export const DEPART = 'Départ';
export const POINT = 'Changer le volume à cet instant';
export const TROP_DE_POINTS = `Un morceau a ${POINTS_VOLUME_MAX} points au plus.`;
export const POINT_DEJA_LA = 'Il y a déjà un point à cet instant.';
export const VOLUME_CONSTANT = 'Revenir à un volume constant';
export const pointA = (instant: string): string => `À ${instant}`;
export const volumeA = (instant: string): string => `Volume à ${instant}`;
export const retirerPointA = (instant: string): string => `Retirer le point à ${instant}`;

export const piste = (rang: number, combien: number): string => (combien > 1 ? `Musique ${rang}` : 'Musique');
export const sonDePiste = (rang: number, coupee: boolean): string => `${coupee ? 'Remettre' : 'Couper'} le son de la piste ${rang}`;
export const NOUVELLE_PISTE = 'Dépose ici pour une nouvelle piste';
export const etendue = (titre: string, debut: string, fin: string): string => `${titre}, de ${debut} à ${fin}`;
export const SANS_ONDE = 'Onde illisible';

export const OUTILS = 'Outils de montage';
export const COUPER = 'Couper ici';
export const DUPLIQUER = 'Dupliquer';
export const SUPPRIMER = 'Supprimer';
export const REDUIRE = 'Réduire les pistes';
export const AGRANDIR = 'Agrandir les pistes';
export const CHOISIR_DABORD = "choisis d'abord un morceau sur les pistes";
export const RIEN_A_AGRANDIR = "il n'y a pas encore de piste à agrandir";
export const DEJA_TOUT = 'toute la vidéo est déjà en vue';
export const DEJA_GRAND = "les pistes ne s'agrandissent pas plus";
export const impossible = (outil: string, raison: string): string => `${outil} : ${raison}`;

export const AVANT_DE_POSER = 'À savoir';
export const duMorceau = (titre: string, phrase: string): string => `« ${titre} » : ${phrase[0].toLowerCase()}${phrase.slice(1)}`;
export const RETIRE = "Un morceau n'est plus dans la bibliothèque. Remplace-le, ou retire-le.";
export const finitAvant = (finS: number): string => `La musique finit à ${duree(finS)}, avant la vidéo.`;
export const TARDIF = "Un morceau commence après la fin de la vidéo : il ne s'entendra pas.";
export const etAutres = (combien: number): string => (combien > 1 ? `Et ${combien} autres choses` : 'Et une autre chose');
export const LE_CHOISIR = 'Le choisir';
export const TOUT_COUPE = 'Le son de toutes les pistes est coupé.';
export const PANNE = 'Un morceau ne se lit pas ici.';
export const REESSAYER = 'Réessayer';
export const CHARGE = 'La musique se charge…';
export const CREDITS = 'Crédits à recopier dans la légende';
export const LES_CREDITS = 'les crédits';

export const TOUT_EFFACER = 'Tout effacer';
export const POSER = 'Poser la musique';
export const REPOSER = 'Poser à nouveau';
export const ETATS_POSE: Record<EtatPose, string> = {
	jamais: 'Pas encore posée sur la vidéo.', a_jour: 'La version finale a cette musique.', depassee: 'La musique a changé depuis la version finale.', perdue: "Le fichier de la version finale n'est plus là. Pose la musique à nouveau.",
};
export const ATTENTE_POSE = 'La pose attend son tour…';
export const poseEnCours = (part: number): string => `Pose de la musique : ${Math.round(part * 100)} %`;
export const POSE_FINIE = 'Musique posée';
export const POSE_ARRETEE = "La pose a été arrêtée. Rien n'a changé.";
export const SANS_DEPART = "Il n'y a pas de vidéo sans musique dans ce dossier : la musique ne peut ni s'entendre ici, ni se poser. Ajoute une version sans musique, ou choisis « Déjà dans la vidéo ».";
export const DEJA_A_JOUR = 'la version finale a déjà cette musique';
export const MORCEAU_MANQUANT = 'un morceau manque';
export const RIEN_A_ENTENDRE = 'le son de toutes les pistes est coupé';
