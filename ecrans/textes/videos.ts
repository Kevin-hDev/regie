// Les mots des écrans Vidéos.
import { dit, enSuite } from '../langue/dire.ts';
import type { Etape } from '../plateforme/contrat/Etape.ts';
import type { EtatFichier } from '../plateforme/contrat/EtatFichier.ts';
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import type { ListeEtapes } from '../plateforme/contrat/ListeEtapes.ts';

export const ETAPES_FIXES = { a_trier: dit('À trier'), publiee: dit('En ligne'), abandonnee: dit('Abandonnée') } as const;
const ETAPE_INCONNUE = dit('En cours');

/** Le nom de l'étape d'une vidéo, tel que la personne l'a écrit dans sa liste. */
export function nomEtape(etape: Etape, listes: ListeEtapes[]): string {
	if (etape.type !== 'en_cours') return ETAPES_FIXES[etape.type];
	return listes.find(({ id }) => id === etape.liste)?.etapes.find(({ id }) => id === etape.etape)?.nom ?? ETAPE_INCONNUE;
}

export const FICHIERS: Record<Exclude<EtatFichier, 'present'>, { nom: string; quoiFaire: string }> = {
	aucun: { nom: dit('Pas encore de vidéo'), quoiFaire: dit('Exporte ta vidéo dans son dossier, puis relis tes dossiers depuis les réglages.') },
	introuvable: { nom: dit('Fichier introuvable'), quoiFaire: dit('Il a été déplacé ou effacé. Remets-le dans son dossier, puis relis tes dossiers depuis les réglages.') },
	source_absente: { nom: dit('Dossier absent'), quoiFaire: dit("Son dossier n'est pas accessible. Branche le disque, ou indique où il est dans les réglages.") },
	dans_le_nuage: { nom: dit('Pas encore sur cet ordinateur'), quoiFaire: dit("Il est rangé en ligne (iCloud ou OneDrive). Télécharge-le depuis le Finder ou l'Explorateur.") },
	en_ecriture: { nom: dit("En cours d'écriture"), quoiFaire: dit("Le fichier est en train de se créer. Attends la fin de l'export, Régie le relira.") },
};
export const fichierAbsent = (etat: EtatFichier): string => (etat === 'present' ? dit('Le fichier est là, Régie doit le relire.') : dit`${FICHIERS[etat].nom}. ${FICHIERS[etat].quoiFaire}`);

export const MANQUES: Record<Exigence, string> = { video: dit('Vidéo à exporter'), script: dit('Script à écrire'), couverture: dit('Couverture à poser'), legende: dit('Légende à écrire'), musique: dit('Musique à régler'), aucun_retour: dit('Retours à traiter'), controle: dit('Contrôle à passer') };
/** Dans une phrase : « il manquait : un script, une couverture ». */
export const PIECES: Record<Exigence, string> = { video: dit('la vidéo'), script: dit('le script'), couverture: dit('la couverture'), legende: dit('la légende'), musique: dit('la musique'), aucun_retour: dit('des retours à traiter'), controle: dit('le contrôle') };

export const RECHERCHER = dit('Rechercher une vidéo');
export const AFFICHAGE = dit('Affichage');
export const AFFICHAGES = { liste: dit('Liste'), grille: dit("Grille d'affiches"), colonnes: dit('Colonnes par étape') };
export const TRIER_PAR = dit('Trier par');
export const TRIS = { date: dit('Dernière modification'), titre: dit('Titre'), duree: dit('Durée'), sortie: dit('Date de sortie'), dossier: dit('Dossier') };
export const FILTRES = dit('Filtres');
export const filtresEnPlace = (nombre: number): string => dit`Filtres, ${nombre} en place`;
export const FILTRE_ETAPE = dit('Étape');
export const FILTRE_MANQUE = dit('Il manque');
export const FILTRE_DOSSIER = dit('Sous-dossier');
export const TOUS_LES_SOUS_DOSSIERS = dit('Tous');
export const avecNombre = (nom: string, nombre: number): string => dit`${nom} (${nombre})`;
export const RETOURS_OUVERTS = dit('Retours ouverts');
export const RETIRER_FILTRES = dit('Retirer les filtres');

export const VIDE = {
	montages: dit("Aucun montage pour l'instant. Commence par « Nouveau montage », ou choisis « Monter » sur une vidéo."),
	'a-trier': dit("Rien à trier : chaque vidéo a son étape."),
	finir: dit('Rien à finir pour le moment. Une vidéo reste ici jusqu’à ce qu’elle soit prête.'),
	pretes: dit('Aucune vidéo n’attend sa date. Une vidéo arrive ici à la dernière étape de sa liste, et passe dans « Programmées » dès qu’elle a un jour de sortie.'),
	toutes: dit("Aucune vidéo pour l'instant. Crée la première, ajoute un dossier dans les réglages, ou dépose-le sur la fenêtre."),
	programmees: dit('Aucune sortie prévue. Ouvre une vidéo sur son onglet « Sorties », ou va au calendrier, pour choisir le jour où elle sort.'),
	publiees: dit("Aucune vidéo en ligne. Classe une vidéo « En ligne » une fois qu'elle est sortie."),
};
export const VIDE_FILTRE = dit('Aucune vidéo ne correspond.');
export const PUBLIEES = dit('En ligne¦pages');
export const horsColonnes = (nombre: number): string => dit`${nombre} {0#vidéo|vidéos} hors des colonnes`;
export const nombreVideos = (nombre: number): string => (nombre === 0 ? dit('aucune vidéo') : dit`${nombre} {0#vidéo|vidéos}`);
export const retoursOuverts = (nombre: number): string => dit`${nombre} {0#retour ouvert|retours ouverts}`;
export const autresManques = (texte: string, autres: number): string => (autres > 0 ? dit`${texte} (+${autres})` : texte);

export const APERCU = dit('Vidéo choisie');
export const LARGEUR_APERCU = dit("Largeur de l'aperçu");
export const DETAILS = { etape: dit('Étape'), duree: dit('Durée'), modifiee: dit('Modifiée'), retours: dit('Retours ouverts'), sortie: dit('Sortie prévue'), dossier: dit('Dossier') };
export const OUVRIR = dit('Ouvrir la vidéo');
export const OUVRIR_COURT = dit('Ouvrir');
export const plusTard = (texte: string): string => dit`${texte}, pour plus tard`;
export const choisies = (nombre: number): string => dit`${nombre} {0#vidéo choisie|vidéos choisies}`;

export const ACTIONS = dit('Actions sur la sélection');
export const CHANGER_ETAPE = dit("Changer d'étape");
export const MARQUER_PUBLIEE = dit('En ligne');
export const MARQUER_ABANDONNEE = dit('Abandonnée');
export const RETIRER_COURT = dit('Retirer de Régie');
export const FICHIERS_RESTENT = dit('(les fichiers restent)');
export const RETIRER = `${RETIRER_COURT} ${FICHIERS_RESTENT}`;
export const retirees = (nombre: number): string => dit`${nombre} {0#vidéo retirée|vidéos retirées} de Régie. Tes fichiers restent à leur place.`;
export const classees = (nombre: number, etape: string, manquait: string[]): string =>
	enSuite(nombre === 1 ? dit`Vidéo classée « ${etape} ».` : dit`${nombre} vidéos classées « ${etape} ».`, manquait.length > 0 && dit`Il manquait : ${manquait.join(dit(', '))}.`);

export const TOUT_CHOISIR = dit('Tout choisir');
export const COCHER = dit('Coche les vidéos à classer ensemble.');
export const CLASSER_CELLE_CI = dit('Classer cette vidéo');
export const choisirDossier = (nombre: number): string => dit`Choisir les ${nombre} vidéos de ce dossier`;
export const DEJA_PUBLIEES = dit('Déjà en ligne');
export const EN_COURS = dit('En cours');
export const abandonnees = (nombre: number): string => (nombre === 1 ? dit('Abandonnée') : dit('Abandonnées'));

export const LISTE_SUIVIE = dit('Liste suivie');
export const AIDE_COLONNES = dit('Glisse une carte vers une autre colonne, ou choisis-la puis Alt et les flèches gauche ou droite.');
export const COLONNE_VIDE = dit('Rien à cette étape.');

export const DEPOSEE = dit('Fichiers déposés');
export const AJOUTER_DOSSIER = dit('Ajouter ce dossier');
export const AJOUTER_SON_DOSSIER = dit('Ajouter son dossier');
export const COPIER = dit('Copier dans le dossier de Régie');
export const AILLEURS = dit("Ces fichiers ne sont dans aucun de tes dossiers de vidéos. Rien n'est copié tant que tu n'as pas choisi.");
export const DEJA_SUIVI = dit('Ce fichier est déjà dans un dossier que Régie suit.');
export const EXAMEN_DEPOT = dit('Régie regarde ce que tu as déposé…');
export const etAutres = (nombre: number): string => dit`et ${nombre} {0#autre fichier|autres fichiers}`;
