// La musique d'une vidéo : ses pistes, sa bibliothèque, ses réglages et sa pose.
import { dit, lieu } from '../langue/dire.ts';
import { PARTIES_MAX, PISTES_MAX, POINTS_VOLUME_MAX } from '../plateforme/contrat/bornes.ts';
import type { ChoixMusique } from '../plateforme/contrat/ChoixMusique.ts';
import type { EtatPose } from '../plateforme/contrat/EtatPose.ts';
import type { GesteMusique } from '../plateforme/contrat/GesteMusique.ts';
import { duree } from './temps.ts';

const nombre = (valeur: number, decimales: number): string => valeur.toLocaleString(lieu(), { minimumFractionDigits: decimales, maximumFractionDigits: decimales }).replace('-', '−');
export const db = (niveau: number): string => dit`${niveau > 0 ? '+' : ''}${nombre(niveau, niveau % 1 === 0 ? 0 : 1)} dB`;
export const fois = (vitesse: number): string => `× ${nombre(vitesse, 2)}`;

export const EMPECHEMENTS = {
	trop_de_pistes: dit`Une vidéo a ${PISTES_MAX} pistes de musique au plus. Retire un morceau, ou pose celui-ci à un endroit libre.`,
	trop_de_morceaux: dit`Une vidéo a ${PARTIES_MAX} morceaux au plus. Retire-en un d'abord.`,
	hors_du_morceau: dit('Mets le trait sur le morceau choisi : clique sur la règle.'),
	dans_un_fondu: dit('Ici, le son monte ou descend : coupe un peu avant ou un peu après.'),
};
export const ailleurs = (piste: number): string => dit`Deux morceaux ne se recouvrent pas en entier dans la même piste : celui-ci est dans la piste ${piste}.`;
export const REVENU = dit('La musique est revenue comme avant.');

/** Ce qui vient d'être fait à la musique. */
export const GESTES: Record<GesteMusique, string> = {
	ajouter: dit('Musique ajoutée'), remplacer: dit('Morceau remplacé'), retirer: dit('Morceau retiré'), deplacer: dit('Morceau déplacé'), raccourcir: dit('Durée du morceau changée'), couper: dit('Morceau coupé'), volume: dit('Volume changé'),
	fondu: dit('Fondu changé'), vitesse: dit('Vitesse changée'), hauteur: dit('Hauteur du son changée'), silence: dit('Son de la piste changé'), reprendre: dit('Réglages repris'),
};
export const TOUT_EFFACE = dit('Musique effacée');
export const CHOIX_NOTE = dit('Choix de la musique noté');

export const CHOIX: Record<Exclude<ChoixMusique, 'a_choisir' | 'ici'>, string> = { dans_le_reseau: dit("S'ajoute dans l'application"), deja_dedans: dit('Déjà dans la vidéo'), sans: dit('Pas de musique') };
export const CHOIX_TITRE = dit('Musique de cette vidéo');
export const RAIL: Record<ChoixMusique, string> = { a_choisir: dit('Musique à choisir'), ici: dit('Musique à choisir'), dans_le_reseau: dit("Musique dans l'application"), deja_dedans: dit('Déjà dans la vidéo'), sans: dit('Pas de musique') };

export const BIBLIOTHEQUE = dit('Bibliothèque');
export const RECHERCHER = dit('Rechercher un morceau');
export const AUCUN = dit('Aucun morceau ne correspond.');
export const VIDE = dit('La bibliothèque ne contient encore aucun son. Ajoute tes musiques et tes bruitages dans les pages Musiques et Bruitages.');
export const ILLISIBLE = dit('Ce morceau ne se lit pas ici.');
export const SANS_FICHIER = dit('Fichier manquant');
export const INTROUVABLE = dit('Morceau introuvable');
export const ecouter = (titre: string, joue: boolean): string => (joue ? dit`Arrêter « ${titre} »` : dit`Écouter « ${titre} »`);
export const ajouterTitre = (titre: string): string => dit`Ajouter « ${titre} » à la vidéo`;
export const mettreALaPlace = (titre: string, avant: string): string => dit`Mettre « ${titre} » à la place de « ${avant} »`;
export const dejaDedans = (titre: string): string => dit`« ${titre} » est dans la vidéo`;
export const DANS_LE_RESEAU = dit("La musique s'ajoute dans l'application du réseau, au moment de publier.");
export const DESIGNER = dit('Coche les morceaux que tu entends dans la vidéo : Régie prépare leurs crédits.');

export const RETOUR = dit('Retour');
export const RETOUR_LISTE = dit('Retour à la liste des musiques');
export const REMPLACER = dit('Remplacer');
export const choisirRemplacant = (titre: string): string => dit`Choisis le morceau qui remplace « ${titre} ».`;
export const ANNULER_REMPLACEMENT = dit('Annuler le remplacement');
export const VOLUME = dit('Volume');
export const FONDU_DEBUT = dit('Fondu de début');
export const FONDU_FIN = dit('Fondu de fin');
export const VITESSE = dit('Vitesse');
export const HAUTEUR = dit('Garder la hauteur du son');
export const PLACE = dit('Place');
export const DUREE = dit('Durée');
export const DEPART = dit('Départ');
export const POINT = dit('Changer le volume à cet instant');
export const TROP_DE_POINTS = dit`Un morceau a ${POINTS_VOLUME_MAX} points au plus.`;
export const POINT_DEJA_LA = dit('Il y a déjà un point à cet instant.');
export const VOLUME_CONSTANT = dit('Revenir à un volume constant');
export const pointA = (instant: string): string => dit`À ${instant}`;
export const volumeA = (instant: string): string => dit`Volume à ${instant}`;
export const retirerPointA = (instant: string): string => dit`Retirer le point à ${instant}`;

export const piste = (rang: number, combien: number): string => (combien > 1 ? dit`Musique ${rang}` : dit('Musique'));
export const sonDePiste = (rang: number, coupee: boolean): string => (coupee ? dit`Remettre le son de la piste ${rang}` : dit`Couper le son de la piste ${rang}`);
export const NOUVELLE_PISTE = dit('Dépose ici pour une nouvelle piste');
export const etendue = (titre: string, debut: string, fin: string): string => dit`${titre}, de ${debut} à ${fin}`;
export const SANS_ONDE = dit('Onde illisible');
export const TROP_LONG_ICI = dit('Trop long pour être écouté ici');

export const OUTILS = dit('Outils de montage');
export const COUPER = dit('Couper ici');
export const DUPLIQUER = dit('Dupliquer');
export const SUPPRIMER = dit('Supprimer');
export const REDUIRE = dit('Réduire les pistes');
export const AGRANDIR = dit('Agrandir les pistes');
export const CHOISIR_DABORD = dit("choisis d'abord un morceau sur les pistes");
export const RIEN_A_AGRANDIR = dit("il n'y a pas encore de piste à agrandir");
export const DEJA_TOUT = dit('toute la vidéo est déjà en vue');
export const DEJA_GRAND = dit("les pistes ne s'agrandissent pas plus");
export const impossible = (outil: string, raison: string): string => dit`${outil} : ${raison}`;

export const AVANT_DE_POSER = dit('À savoir');
export const duMorceau = (titre: string, phrase: string): string => dit`« ${titre} » : ${phrase[0].toLowerCase()}${phrase.slice(1)}`;
export const RETIRE = dit("Un morceau n'est plus dans la bibliothèque. Remplace-le, ou retire-le.");
export const finitAvant = (finS: number): string => dit`La musique finit à ${duree(finS)}, avant la vidéo.`;
export const TARDIF = dit("Un morceau commence après la fin de la vidéo : il ne s'entendra pas.");
export const etAutres = (combien: number): string => (combien > 1 ? dit`Et ${combien} autres choses` : dit('Et une autre chose'));
export const LE_CHOISIR = dit('Le choisir');
export const TOUT_COUPE = dit('Le son de toutes les pistes est coupé.');
export const PANNE = dit('Un morceau ne se lit pas ici.');
export const REESSAYER = dit('Réessayer');
export const CHARGE = dit('La musique se charge…');
export const CREDITS = dit('Crédits à recopier dans la légende');
export const LES_CREDITS = dit('les crédits');

export const TOUT_EFFACER = dit('Tout effacer');
export const POSER = dit('Poser la musique');
export const REPOSER = dit('Poser à nouveau');
export const ETATS_POSE: Record<EtatPose, string> = {
	jamais: dit('Pas encore posée sur la vidéo.'), a_jour: dit('La version finale a cette musique.'), depassee: dit('La musique a changé depuis la version finale.'), perdue: dit("Le fichier de la version finale n'est plus là. Pose la musique à nouveau."),
};
export const ATTENTE_POSE = dit('La pose attend son tour…');
export const poseEnCours = (part: number): string => dit`Pose de la musique : ${Math.round(part * 100)} %`;
export const POSE_FINIE = dit('Musique posée');
export const POSE_ARRETEE = dit("La pose a été arrêtée. Rien n'a changé.");
export const SANS_DEPART = dit("Il n'y a pas de vidéo sans musique dans ce dossier : la musique ne peut ni s'entendre ici, ni se poser. Ajoute une version sans musique, ou choisis « Déjà dans la vidéo ».");
export const DEJA_A_JOUR = dit('la version finale a déjà cette musique');
export const MORCEAU_MANQUANT = dit('un morceau manque');
export const RIEN_A_ENTENDRE = dit('le son de toutes les pistes est coupé');
