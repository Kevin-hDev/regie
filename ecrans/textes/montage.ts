// Les mots de l'écran Montage.
import { dit } from '../langue/dire.ts';
import type { Empechement } from '../montage/appliquer.ts';
import { IMAGES_DESSUS_MAX, TEXTES_MAX } from '../plateforme/contrat/bornes.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import { TITRES } from './ecrans.ts';

export const MONTER = dit('Monter');
export const OUVRIR_MONTAGE = dit('Ouvrir le montage');
export const NOUVEAU_MONTAGE = dit('Nouveau montage');
export const MONTAGE_CREE = dit('Montage créé.');
export const REMISE_DANS_MONTAGES = dit('De nouveau dans Montages.');
export const RETIRER_DE_MONTAGES = dit('Retirer de Montages');
export const retireesDeMontages = (nombre: number): string => dit`${nombre} {0#vidéo retirée|vidéos retirées} de Montages. {0#Son montage est gardé|Leurs montages sont gardés}.`;

export const MEDIAS = dit('Médias');
export const SONS = dit('Sons');
export const RAYONS_SONS: Record<Exclude<Rayon, 'image'>, string> = { musique: TITRES.musiques, bruitage: TITRES.bruitages, voix: TITRES.voix };
export const RECHERCHER = dit('Rechercher');
export const AJOUTER_FICHIERS = dit('Ajouter des vidéos ou des photos');
export const CHOISIR_FICHIERS = dit('Choisir des fichiers');
export const PRENDRE_DANS_REGIE = dit('Prendre dans Régie');
export const QUELLE_VIDEO = dit('Quelle vidéo prendre ?');
export const SANS_FILM = dit("Cette vidéo n'a pas encore de film.");
export const VIDE_VOLET = dit('Glisse ici tes vidéos, tes photos et tes sons.');
export const AUCUNE_PISTE = dit("Aucune piste pour l'instant");
export const PISTES_VIDES = dit('Glisse une vidéo ici pour commencer. Les originaux ne sont jamais modifiés.');
export const RIEN_TROUVE = dit('Rien ne correspond.');

export const DANS_LE_MONTAGE = dit('Dans le montage');
export const AJOUTER_AU_MONTAGE = dit('Ajouter au montage');
export const RETIRER_DU_MONTAGE = dit('Retirer du montage');
export const RETROUVER = dit('Retrouver le fichier');
export const INTROUVABLE = dit('Fichier introuvable');
export const ajouterSon = (titre: string): string => dit`Ajouter « ${titre} » au montage`;
export const LISTE_MEDIAS = dit('Fichiers du montage');
export const LISTE_SONS = dit('Sons de la bibliothèque');
export const AUCUN_SON = dit("Aucun son ici pour l'instant.");
export const COMMANDES_AJOUT = dit('Ajouter');

export const PREPARE = dit('Régie prépare cette vidéo.');
export const PREPARATION = dit('Préparation');
export const AJOUT = dit('Ajout au montage');
export const RETIRE = dit('Retiré du montage.');
export const ENREGISTRE = (quand: string): string => dit`Enregistré à ${quand}`;
export const LECTEUR_VIDE = dit('Le montage est vide.');
export const PANNE = dit("L'image ou un son de ce montage ne se lit pas ici.");
export const RELANCER = dit('Réessayer');

export const AILLEURS = dit("Ce fichier n'est dans aucun dossier de Régie.");
export const DEPOSE = dit("Fichier d'ailleurs");
export const copierACote = (taille: string): string => dit`Le copier à côté de la vidéo (${taille})`;
export const SON_AILLEURS = dit("Un son venu d'ailleurs entre d'abord dans la bibliothèque, puis se pose au trait de lecture.");
export const OU_LE_RANGER = dit('Où le ranger dans la bibliothèque');
export const RANGER_ET_POSER = dit('Le ranger et le poser');
export const SEUL_A_RETROUVER = dit('Choisis un seul fichier.');
export const refuse = (nom: string): string => dit`« ${nom} » : un montage prend des vidéos, des photos et des sons, rien d'autre.`;

export const ILLISIBLE = dit('Ce montage ne se lit pas.');
export const ILLISIBLE_SANS_SAUVEGARDE = dit("Ce montage ne se lit pas, et aucune sauvegarde ne peut le rendre. Tu peux le refaire en partant de la vidéo : Régie garde le fichier abîmé.");
export const REPARTIR_DE_LA_VIDEO = dit('Repartir de la vidéo');
export const reprendreLaSauvegarde = (jour: string): string => dit`Reprendre la sauvegarde du ${jour}`;
export const TROP_RECENT = dit("Ce montage vient d'une Régie plus récente. Mets Régie à jour pour le modifier.");
export const PAS_DE_MONTAGE = dit("Cette vidéo n'a pas encore de montage.");
export const CHANGE_AILLEURS = dit("Ce montage vient de changer. Ton dernier geste n'a pas été gardé.");
export const TROP_D_UN_COUP = dit("Ce geste change trop de choses d'un coup. Choisis moins d'éléments, puis recommence.");
export const MUSIQUE_AU_MONTAGE = dit('La musique de cette vidéo se règle dans son montage.');

/** Ce qu'un geste refusé dit, dans les mots du moteur quand il en a. */
export const EMPECHEMENTS: Record<Empechement, string> = {
	introuvable: dit("Ce plan, ce texte, ce son ou ce fichier n'est plus dans le montage. Relis-le, puis recommence."),
	trop_loin: dit('Ce plan va plus loin que la fin de son fichier.'),
	trop_pres_du_bord: dit('Un plan ne se coupe pas si près de son bord.'),
	sert_encore: dit("Ce fichier sert encore dans le montage. Retire d'abord le plan, l'image ou le son."),
	mauvais_genre: dit('Ce fichier ne va pas sur cette piste.'),
	reserve_a_la_musique: dit('Baisser sous la voix ne vaut que pour la musique.'),
	trop_de_plans: dit('Ce montage a trop de plans.'),
	trop_de_sons: dit('Ce montage a trop de sons.'),
	trop_de_dessus: dit`Un montage porte au plus ${TEXTES_MAX} textes et ${IMAGES_DESSUS_MAX} images par-dessus.`,
	trop_long: dit('Ce montage est trop long.'),
};
