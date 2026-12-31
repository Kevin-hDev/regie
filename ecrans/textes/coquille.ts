// La fenêtre : barre latérale, commandes, travaux en cours, avis.
import { dit } from '../langue/dire.ts';
import type { EtatTravail } from '../plateforme/contrat/EtatTravail.ts';
import type { GenreTravail } from '../plateforme/contrat/GenreTravail.ts';
import type { SourceVue } from '../plateforme/contrat/SourceVue.ts';

export const DOSSIER = dit('Dossier');
export const TOUS_LES_DOSSIERS = dit('Tous les dossiers');
export const dossierVide = (nom: string): string => dit`Aucune vidéo dans « ${nom} » pour l'instant.`;

/** Deux dossiers du même nom se distinguent par celui qui les contient. */
export function nomDeDossier({ nom, lieu }: SourceVue, tous: SourceVue[]): string {
	const contenant = tous.filter((un) => un.nom === nom).length > 1 ? lieu?.split(/[/\\]/).filter(Boolean).at(-2) : undefined;
	return contenant === undefined ? nom : dit`${contenant} / ${nom}`;
}

export const RUBRIQUES = dit('Rubriques');
export const REPLIER = dit('Replier la barre');
export const MONTRER = dit('Montrer la barre');
export const PRECEDENT = dit('Précédent');
export const SUIVANT = dit('Suivant');
export const BOUTONS_FENETRE = dit('Boutons de la fenêtre');
export const REDUIRE = dit('Réduire');
export const AGRANDIR = dit('Agrandir ou rétablir');
export const REGLAGE_BARRE = dit('Réglage de la barre latérale');
export const LARGEUR_BARRE = dit('Largeur de la barre latérale');
export const RECHERCHER_PARTOUT = dit('Rechercher partout');
export const TRAVAUX = dit('Travaux en cours');
export const GENRES: Record<GenreTravail, string> = { automations: dit('Lecture de Fewchat'), connexion_fewchat: dit('Recherche de ton Fewchat'), metricool: dit('Lecture de Metricool'), mise_a_jour: dit('Mise à jour de Régie'), connexion_metricool: dit('Connexion à Metricool'), mesurer: dit('Mesure de la vidéo'), copie_de_lecture: dit('Copie pour la lecture'), preparer_montage: dit('Copies pour le montage'), ajouter_au_montage: dit('Ajout au montage'), export: dit('Export'), images_montage: dit('Images du montage'), copie: dit('Copie dans le dossier de Régie'), poser_musique: dit('Musique posée sur la vidéo'), couverture: dit('Fabrication de la couverture'), analyser: dit('Contrôle de la vidéo'), onde: dit('Dessin du son'), planche: dit('Images à regarder'), ecoute: dit('Écoute des paroles'), sous_titres: dit('Écriture des sous-titres'), telechargement: dit('Installation du modèle qui écoute'), transformation: dit('Fabrication du fichier'), menage: dit('Recherche de fichiers en trop'), jeter: dit('Mise à la corbeille'), envoi: dit('Envoi au téléphone'), claude_code: dit('Réponse de Claude Code') };
export const EN_ATTENTE = dit('En attente');
/** part : de 0 à 1, null tant qu'il attend. */
export const travailEnCours = (nom: string, part: number | null): string => (part === null ? dit`${nom} : en attente` : dit`${nom} : ${Math.round(part * 100)} %`);
export const partDe = (etat: EtatTravail): number | null => (etat.type === 'en_cours' ? etat.part : null);
/** « 62 % », ou « En attente ». */
export const avancee = (etat: EtatTravail): string => (etat.type === 'en_cours' ? dit`${Math.round(etat.part * 100)} %` : EN_ATTENTE);
export const arreter = (nom: string): string => dit`Arrêter : ${nom}`;
export const zoom = (palier: number): string => dit`Zoom ${palier} %`;
export const annule = (quoi: string): string => dit`Annulé : ${quoi}`;
export const AIDE_TITRE = dit('Raccourcis du clavier');
