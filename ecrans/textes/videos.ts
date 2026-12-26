// Les mots des écrans Vidéos.
import type { Etape } from '../plateforme/contrat/Etape.ts';
import type { EtatFichier } from '../plateforme/contrat/EtatFichier.ts';
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../plateforme/contrat/ListeEtapes.ts';
import { combien } from './francais.ts';

export const ETAPES_FIXES = { a_trier: 'À trier', publiee: 'En ligne', abandonnee: 'Abandonnée' } as const;
export const ETAPE_INCONNUE = 'En cours';

/** Le nom de l'étape d'une vidéo, tel que la personne l'a écrit dans sa liste. */
export function nomEtape(etape: Etape, listes: ListeEtapes[]): string {
	if (etape.type !== 'en_cours') return ETAPES_FIXES[etape.type];
	return listes.find(({ id }) => id === etape.liste)?.etapes.find(({ id }) => id === etape.etape)?.nom ?? ETAPE_INCONNUE;
}

export const FICHIERS: Record<Exclude<EtatFichier, 'present'>, { nom: string; quoiFaire: string }> = {
	aucun: { nom: 'Pas encore de vidéo', quoiFaire: 'Exporte ta vidéo dans son dossier, puis relis tes dossiers depuis les réglages.' },
	introuvable: { nom: 'Fichier introuvable', quoiFaire: 'Il a été déplacé ou effacé. Remets-le dans son dossier, puis relis tes dossiers depuis les réglages.' },
	source_absente: { nom: 'Dossier absent', quoiFaire: "Son dossier n'est pas accessible. Branche le disque, ou indique où il est dans les réglages." },
	dans_le_nuage: { nom: 'Pas encore sur cet ordinateur', quoiFaire: "Il est rangé en ligne (iCloud ou OneDrive). Télécharge-le depuis le Finder ou l'Explorateur." },
	en_ecriture: { nom: "En cours d'écriture", quoiFaire: "Le fichier est en train de se créer. Attends la fin de l'export, Régie le relira." },
};
export const fichierAbsent = (etat: EtatFichier): string => (etat === 'present' ? 'Le fichier est là, Régie doit le relire.' : `${FICHIERS[etat].nom}. ${FICHIERS[etat].quoiFaire}`);

export const MANQUES: Record<Exigence, string> = { video: 'Vidéo à exporter', script: 'Script à écrire', couverture: 'Couverture à poser', legende: 'Légende à écrire', musique: 'Musique à régler', aucun_retour: 'Retours à traiter', controle: 'Contrôle à passer' };
/** Dans une phrase : « il manquait : un script, une couverture ». */
export const PIECES: Record<Exigence, string> = { video: 'la vidéo', script: 'le script', couverture: 'la couverture', legende: 'la légende', musique: 'la musique', aucun_retour: 'des retours à traiter', controle: 'le contrôle' };

export const RECHERCHER = 'Rechercher une vidéo';
export const AFFICHAGE = 'Affichage';
export const AFFICHAGES = { liste: 'Liste', grille: "Grille d'affiches", colonnes: 'Colonnes par étape' };
export const TRIER_PAR = 'Trier par';
export const TRIS = { date: 'Dernière modification', titre: 'Titre', duree: 'Durée', sortie: 'Date de sortie', dossier: 'Dossier' };
export const FILTRES = 'Filtres';
export const filtresEnPlace = (nombre: number): string => `Filtres, ${nombre} en place`;
export const FILTRE_ETAPE = 'Étape';
export const FILTRE_MANQUE = 'Il manque';
export const FILTRE_DOSSIER = 'Sous-dossier';
export const TOUS_LES_SOUS_DOSSIERS = 'Tous';
export const avecNombre = (nom: string, nombre: number): string => `${nom} (${nombre})`;
export const RETOURS_OUVERTS = 'Retours ouverts';
export const RETIRER_FILTRES = 'Retirer les filtres';

export const VIDE = {
	'a-trier': "Rien à trier : chaque vidéo a son étape.",
	finir: 'Rien à finir pour le moment. Une vidéo reste ici jusqu’à ce qu’elle soit prête.',
	pretes: 'Aucune vidéo n’attend sa date. Une vidéo arrive ici à la dernière étape de sa liste, et passe dans « Programmées » dès qu’elle a un jour de sortie.',
	toutes: "Aucune vidéo pour l'instant. Crée la première, ajoute un dossier dans les réglages, ou dépose-le sur la fenêtre.",
	programmees: 'Aucune sortie prévue. Ouvre une vidéo sur son onglet « Sorties », ou va au calendrier, pour choisir le jour où elle sort.',
	publiees: "Aucune vidéo en ligne. Classe une vidéo « En ligne » une fois qu'elle est sortie.",
};
export const VIDE_FILTRE = 'Aucune vidéo ne correspond.';
export const PUBLIEES = 'En ligne';
export const horsColonnes = (nombre: number): string => `${combien(nombre, 'vidéo')} hors des colonnes`;
export const nombreVideos = (nombre: number): string => combien(nombre, 'vidéo', 'vidéos', 'aucune vidéo');
export const retoursOuverts = (nombre: number): string => combien(nombre, 'retour ouvert', 'retours ouverts');
export const autresManques = (texte: string, autres: number): string => (autres > 0 ? `${texte} (+${autres})` : texte);

export const APERCU = 'Vidéo choisie';
export const LARGEUR_APERCU = "Largeur de l'aperçu";
export const DETAILS = { etape: 'Étape', duree: 'Durée', modifiee: 'Modifiée', retours: 'Retours ouverts', sortie: 'Sortie prévue', dossier: 'Dossier' };
export const OUVRIR = 'Ouvrir la vidéo';
export const OUVRIR_COURT = 'Ouvrir';
export const plusTard = (texte: string): string => `${texte}, pour plus tard`;
export const choisies = (nombre: number): string => combien(nombre, 'vidéo choisie', 'vidéos choisies');

export const ACTIONS = 'Actions sur la sélection';
export const CHANGER_ETAPE = "Changer d'étape";
export const MARQUER_PUBLIEE = 'En ligne';
export const MARQUER_ABANDONNEE = 'Abandonnée';
export const RETIRER_COURT = 'Retirer de Régie';
export const FICHIERS_RESTENT = '(les fichiers restent)';
export const RETIRER = `${RETIRER_COURT} ${FICHIERS_RESTENT}`;
export const retirees = (nombre: number): string => `${combien(nombre, 'vidéo retirée', 'vidéos retirées')} de Régie. Tes fichiers restent à leur place.`;
export const classees = (nombre: number, etape: string, manquait: string[]): string =>
	`${nombre === 1 ? 'Vidéo classée' : `${combien(nombre, 'vidéo')} classées`} « ${etape} ».${manquait.length === 0 ? '' : ` Il manquait : ${manquait.join(', ')}.`}`;

export const TOUT_CHOISIR = 'Tout choisir';
export const COCHER = 'Coche les vidéos à classer ensemble.';
export const CLASSER_CELLE_CI = 'Classer cette vidéo';
export const choisirDossier = (nombre: number): string => `Choisir les ${nombre} vidéos de ce dossier`;
export const DEJA_PUBLIEES = 'Déjà en ligne';
export const EN_COURS = 'En cours';
export const abandonnees = (nombre: number): string => (nombre === 1 ? 'Abandonnée' : 'Abandonnées');

export const LISTE_SUIVIE = 'Liste suivie';
export const AIDE_COLONNES = 'Glisse une carte vers une autre colonne, ou choisis-la puis Alt et les flèches gauche ou droite.';
export const COLONNE_VIDE = 'Rien à cette étape.';

export const DEPOSEE = 'Fichiers déposés';
export const AJOUTER_DOSSIER = 'Ajouter ce dossier';
export const AJOUTER_SON_DOSSIER = 'Ajouter son dossier';
export const COPIER = 'Copier dans le dossier de Régie';
export const AILLEURS = "Ces fichiers ne sont dans aucun de tes dossiers de vidéos. Rien n'est copié tant que tu n'as pas choisi.";
export const DEJA_SUIVI = 'Ce fichier est déjà dans un dossier que Régie suit.';
export const EXAMEN_DEPOT = 'Régie regarde ce que tu as déposé…';
export const etAutres = (nombre: number): string => `et ${combien(nombre, 'autre fichier', 'autres fichiers')}`;
