// La fenêtre : barre latérale, commandes, travaux en cours, avis.
import type { GenreTravail } from '../plateforme/contrat/GenreTravail.ts';
import type { SourceVue } from '../plateforme/contrat/SourceVue.ts';

export const DOSSIER = 'Dossier';
export const TOUS_LES_DOSSIERS = 'Tous les dossiers';
export const dossierVide = (nom: string): string => `Aucune vidéo dans « ${nom} » pour l'instant.`;

/** Deux dossiers du même nom se distinguent par celui qui les contient. */
export function nomDeDossier({ nom, lieu }: SourceVue, tous: SourceVue[]): string {
	const contenant = tous.filter((un) => un.nom === nom).length > 1 ? lieu?.split(/[/\\]/).filter(Boolean).at(-2) : undefined;
	return contenant === undefined ? nom : `${contenant} / ${nom}`;
}

export const RUBRIQUES = 'Rubriques';
export const REPLIER = 'Replier la barre';
export const MONTRER = 'Montrer la barre';
export const PRECEDENT = 'Précédent';
export const SUIVANT = 'Suivant';
export const BOUTONS_FENETRE = 'Boutons de la fenêtre';
export const REDUIRE = 'Réduire';
export const AGRANDIR = 'Agrandir ou rétablir';
export const REGLAGE_BARRE = 'Réglage de la barre latérale';
export const LARGEUR_BARRE = 'Largeur de la barre latérale';
export const RECHERCHER_PARTOUT = 'Rechercher partout';
export const TRAVAUX = 'Travaux en cours';
export const GENRES: Record<GenreTravail, string> = { automations: 'Lecture de Fewchat', connexion_fewchat: 'Recherche de ton Fewchat', metricool: 'Lecture de Metricool', mise_a_jour: 'Mise à jour de Régie', connexion_metricool: 'Connexion à Metricool', mesurer: 'Mesure de la vidéo', copie_de_lecture: 'Copie pour la lecture', copie: 'Copie dans le dossier de Régie', poser_musique: 'Musique posée sur la vidéo', couverture: 'Fabrication de la couverture', analyser: 'Contrôle de la vidéo', onde: 'Dessin du son', planche: 'Images à regarder', ecoute: 'Écoute des paroles', telechargement: 'Installation du modèle qui écoute', transformation: 'Fabrication du fichier', menage: 'Recherche de fichiers en trop', jeter: 'Mise à la corbeille', envoi: 'Envoi au téléphone', claude_code: 'Réponse de Claude Code' };
export const EN_ATTENTE = 'En attente';
/** part : de 0 à 1, null tant qu'il attend. */
export const travailEnCours = (nom: string, part: number | null): string => `${nom} : ${part === null ? 'en attente' : `${Math.round(part * 100)} %`}`;
export const arreter = (nom: string): string => `Arrêter : ${nom}`;
export const zoom = (palier: number): string => `Zoom ${palier} %`;
export const annule = (quoi: string): string => `Annulé : ${quoi}`;
export const AIDE_TITRE = 'Raccourcis du clavier';
