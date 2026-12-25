// Les mots de la bibliothèque : Musiques, Bruitages, Images.
import type { Alerte } from '../plateforme/contrat/Alerte.ts';
import type { ContentId } from '../plateforme/contrat/ContentId.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import type { Refuse } from '../plateforme/contrat/Refuse.ts';
import type { Reglee } from '../plateforme/contrat/Reglee.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { TITRES } from './ecrans.ts';
import { combien, nomReseau } from './francais.ts';
import { jour } from './temps.ts';

type MotsRayon = { titre: string; nombre: (nombre: number) => string; rechercher: string; vide: string; choisi: string };
export const RAYONS: Record<Rayon, MotsRayon> = {
	musique: { titre: TITRES.musiques, nombre: (nombre) => combien(nombre, 'morceau', 'morceaux', 'aucun morceau'), rechercher: 'Rechercher une musique', vide: "Aucune musique pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre.", choisi: 'Musique choisie' },
	bruitage: { titre: TITRES.bruitages, nombre: (nombre) => combien(nombre, 'bruitage', 'bruitages', 'aucun bruitage'), rechercher: 'Rechercher un bruitage', vide: "Aucun bruitage pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre.", choisi: 'Bruitage choisi' },
	image: { titre: TITRES.images, nombre: (nombre) => combien(nombre, 'image', 'images', 'aucune image'), rechercher: 'Rechercher une image', vide: "Aucune image pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre.", choisi: 'Image choisie' },
};

/** Un jour sans heure : lu tel quel, il serait celui de Londres, et la veille en Amérique. */
export const leJour = (date: string): string => jour(`${date}T00:00`);

/** « 25 déc. » porte déjà son point. */
const finir = (phrase: string): string => (phrase.endsWith('.') ? phrase : `${phrase}.`);

/** `nom` tient sur la ligne de la liste ; `phrase` explique, dans la fiche. */
type Mots = { nom: string; phrase: string };
const dansJours = (jours: number): string => (jours === 0 ? "aujourd'hui" : jours === 1 ? 'demain' : `dans ${jours} jours`);
export const ALERTES: { [T in Alerte['type']]: (alerte: Extract<Alerte, { type: T }>) => Mots } = {
	fichier_absent: () => ({ nom: 'Fichier absent', phrase: "Le fichier n'est plus dans le dossier de Régie. Remets-le à sa place, ou retire-le de la bibliothèque." }),
	reclamation_ouverte: () => ({ nom: 'Réclamation ouverte', phrase: "Quelqu'un réclame des droits, et ce n'est pas encore réglé." }),
	expiree: ({ le }) => ({ nom: 'Licence expirée', phrase: finir(`Dernier jour de la licence : ${leJour(le)}`) }),
	licence_a_completer: () => ({ nom: 'Licence à compléter', phrase: "Sans licence notée, Régie ne peut pas te dire ce qu'elle demande." }),
	expire_bientot: ({ le, jours }) => ({ nom: `Expire ${dansJours(jours)}`, phrase: `Dernier jour de la licence : ${leJour(le)}, ${dansJours(jours)}.` }),
	modification_interdite: () => ({ nom: 'Ne se modifie pas', phrase: 'La licence notée interdit de diffuser une version modifiée. Une musique posée sous une voix en est une.' }),
	non_commercial: () => ({ nom: 'Non commercial', phrase: "La licence notée interdit l'usage commercial." }),
	sans_preuve: () => ({ nom: 'Preuve à ajouter', phrase: "Rien ne montre encore que tu as cette licence. Ajoute la facture, le contrat ou le message de l'auteur." }),
	credit_incomplet: () => ({ nom: 'Crédit incomplet', phrase: "La licence notée demande de citer l'auteur : il manque son nom ou le lien." }),
	content_id: () => ({ nom: 'Content ID', phrase: 'Ce son est inscrit à Content ID : le réseau peut signaler ta vidéo, même quand la licence est respectée.' }),
};
/** Ce que la ligne tait : les autres alertes. */
export const autresAlertes = (nombre: number): string => `+${nombre}`;

export const AJOUTER = 'Ajouter';
export const COPIE_EN_COURS = 'Copie en cours…';
export const TRIER_PAR = 'Trier par';
export const TRIS = { titre: 'Titre', ajout: "Date d'ajout", duree: 'Durée', videos: 'Nombre de vidéos' };
export const A_REGLER = 'À régler';
export const A_RENOUVELER = 'Licence à renouveler, déjà en vidéo';
export const FILTRE_ETIQUETTES = 'Étiquettes';
export const VIDE_FILTRE = 'Rien ne correspond.';
export const LARGEUR_FICHE = 'Largeur de la fiche';
export const nombreVideos = (nombre: number): string => combien(nombre, 'vidéo');

// Ajouter des fichiers
const accorder = (nombre: number, rayon: Rayon, mot: string): string => `${mot}${rayon === 'bruitage' ? '' : 'e'}${nombre > 1 ? 's' : ''}`;
const NOMS: Record<Rayon, string> = { musique: 'musique', bruitage: 'bruitage', image: 'image' };
const DEJA = (nombre: number): string => (nombre === 1 ? '1 fichier y était déjà' : `${nombre} fichiers y étaient déjà`);
/** ailleurs : le rayon où se trouve déjà le seul fichier donné, quand ce n'est pas celui-ci. */
export function bilanAjout(rayon: Rayon, { ajoutes, dejaLa, refuses, ailleurs }: { ajoutes: number; dejaLa: number; refuses: Refuse[]; ailleurs?: Rayon }): string {
	const phrases = [
		ajoutes > 0 && `${combien(ajoutes, NOMS[rayon])} ${accorder(ajoutes, rayon, 'ajouté')}.`,
		dejaLa > 0 && `${ajoutes > 0 ? DEJA(dejaLa) : dejaLa === 1 ? `Ce fichier est déjà dans ta bibliothèque${ailleurs ? `, rubrique ${RAYONS[ailleurs].titre}` : ''}` : `Ces ${dejaLa} fichiers sont déjà dans ta bibliothèque`}.`,
		refuses.length === 1 && `« ${refuses[0].nom} » n'a pas été ajouté : ${refuses[0].message}`,
		refuses.length > 1 && `${refuses.length} fichiers refusés.`,
	];
	return phrases.filter(Boolean).join(' ');
}
export const REFUSES = 'Fichiers refusés';

// La fiche
export const IL_MANQUE = 'À noter';
export const COMPLETER = { licence: 'Choisir la licence', auteur: "Noter l'auteur", lien: 'Noter la source', preuve: 'Ajouter une preuve' };
export const modifier = (quoi: string): string => `Modifier : ${quoi}`;
export const CHAMPS = { titre: 'Titre', auteur: 'Auteur', lien: 'Source', credit: 'Crédit' };
export const NOTES = { titre: 'Titre changé.', auteur: 'Auteur noté.', lien: 'Source notée.', credit: 'Crédit changé.', rayon: 'Changé de rubrique.', etiquettes: 'Étiquettes changées.', licence: 'Licence notée.', content_id: 'Content ID noté.' };
export const NON_NOTE = 'Pas noté';
export const NON_NOTEE = 'Pas notée';
export const SANS_AUTEUR = 'Auteur pas noté';
export const EXEMPLE_LIEN = 'https://…';
export const DETAILS = { duree: 'Durée', dimensions: 'Dimensions', contentId: 'Content ID', licence: 'Licence', fin: 'Dernier jour', luLe: 'Licence lue le', source: 'Source', rayon: 'Rubrique', ajoute: 'Ajouté le' };
export const AIDE_CONTENT_ID = 'Content ID est un registre de sons protégés. Quand un son y est inscrit, un réseau comme YouTube le reconnaît tout seul et peut signaler ou bloquer la vidéo.';
export const CONTENT_ID: Record<ContentId, string> = { oui: 'Inscrit', non: 'Pas inscrit', inconnu: 'À vérifier' };
export const dimensions = (largeur: number, hauteur: number): string => `${largeur} × ${hauteur}`;
export const IMAGE_ILLISIBLE = "Cette image ne se montre pas ici. Son fichier n'a pas bougé.";
export const SON_ILLISIBLE = 'Ce son ne se lit pas ici.';
export const PLACE = 'Place';
export const ecouter = (titre: string): string => `Écouter ${titre}`;
export const ETIQUETTES = 'Étiquettes';
export const AJOUTER_ETIQUETTE = 'Ajouter une étiquette';
export const ETIQUETTES_PLEINES = "C'est le maximum d'étiquettes.";
export const retirerEtiquette = (nom: string): string => `Retirer l'étiquette ${nom}`;
export const OU_IL_SERT = 'Où il sert';
export const NULLE_PART = "Dans aucune vidéo pour l'instant.";
export const RETIRER = 'Retirer de la bibliothèque';
export const retire = (titre: string): string => `« ${titre} » est retiré de la bibliothèque.`;
export const RETRAIT_REFUSE = 'Encore dans une vidéo';

// Le crédit
export const CREDIT = 'Crédit à recopier';
export const LE_CREDIT = 'le crédit';
export const REVENIR_CREDIT = 'Revenir à celui de Régie';
export const AIDE_CREDIT = 'Entrée pour garder, Échap pour laisser tomber.';
export const SANS_CREDIT: Record<Reglee, string> = { oui: "La licence notée demande de citer l'auteur. Note son nom et la source : Régie écrira la phrase.", non: "La licence notée ne demande pas de citer l'auteur.", a_verifier: "Regarde dans ta licence si l'auteur doit être cité." };

// Les preuves
export const PREUVES = 'Preuves';
export const SANS_PREUVE = 'Aucun fichier. Une facture, un contrat ou une capture de la page suffit.';
export const PREUVES_PLEINES = "C'est le maximum de preuves pour un même élément.";
export const ABIMEE = 'Abîmée';
export const PREUVE_ABIMEE = "Le fichier a changé ou disparu depuis son ajout. Retire-le, puis ajoute l'original.";
export const PREUVE_AJOUTEE = (nombre: number): string => (nombre === 1 ? 'Preuve ajoutée.' : `${nombre} preuves ajoutées.`);
export const PREUVE_RETIREE = 'Preuve retirée.';
export const retirerPreuve = (nom: string): string => `Retirer la preuve ${nom}`;
export const montrerPreuve = (nom: string): string => `Montrer la preuve ${nom}`;
export const DOSSIER_PREUVE = 'Dossier de preuve';
export const dossierEcrit = (nom: string, lieu: string): string => `« ${nom} » est écrit dans « ${lieu} ».`;

// Les réclamations
export const RECLAMATIONS = 'Réclamations';
export const SANS_RECLAMATION = 'Aucune.';
export const NOTER_RECLAMATION = 'Noter une réclamation';
export const RECLAMATION_TEXTE = "Ce qu'on te demande";
export const RECLAMATION_EXEMPLE = 'Le message reçu, ou ce que le réseau affiche';
export const RECLAMATION_VIDE = "Écris d'abord ce qu'on te demande.";
export const RECLAMATION_RESEAU = 'Réseau';
export const RECLAMATION_VIDEO = 'Vidéo concernée';
export const PAS_PRECISE = 'Pas précisé';
export const RECLAMATION_NOTEE = 'Réclamation notée.';
export const RECLAMATION_RETIREE = 'Réclamation retirée.';
export const reglee = (oui: boolean): string => (oui ? 'Réglée' : 'Ouverte');
export const REGLER = 'Marquer réglée';
export const ROUVRIR = 'Rouvrir';
export const changee = (oui: boolean): string => (oui ? 'Réclamation réglée.' : 'Réclamation rouverte.');
export const RETIRER_RECLAMATION = 'Retirer';
export const NOTER = 'Noter';
export const RESEAUX: Record<Reseau, string> = { tiktok: nomReseau('tiktok'), instagram: nomReseau('instagram'), youtube: nomReseau('youtube'), facebook: 'Facebook', linkedin: 'LinkedIn', x: 'X', autre: 'Autre' };

// La licence
export const LICENCE = 'Licence';
export const LICENCES_CONNUES = 'Licences';
export const CHOISIR_LICENCE = "Choisis une licence pour lire ce qu'elle demande.";
export const CE_QU_ELLE_DEMANDE = { citer: "Citer l'auteur", commercial: 'Usage commercial permis', modifier: 'Modification permise' };
export const REPONSES: Record<Reglee, string> = { oui: 'Oui', non: 'Non', a_verifier: 'À vérifier' };
export const TEXTE_OFFICIEL = 'Ouvrir le texte officiel';
export const VERSION_LUE = 'Régie a lu la version 4.0. Une autre version a son propre texte : vérifie-le.';
export const luLe = (date: string): string => finir(`Texte lu par Régie le ${leJour(date)}`);
export const VERSION = 'Version';
export const PRECISION = { exigee: 'Nom de la licence', libre: 'Précision (facultatif)' };
export const PRECISION_EXEMPLE = { exigee: 'Comme sur la page du fichier', libre: "Numéro de commande, nom de l'offre" };
export const PRECISION_VIDE = 'Écris le nom de cette licence.';
export const FIN = 'Dernier jour de la licence (facultatif)';
export const FIN_EXEMPLE = 'jj/mm/aaaa';
export const FIN_FAUSSE = "Cette date n'existe pas. Écris-la jour/mois/année, comme 31/12/2027.";
export const NOTER_LICENCE = 'Noter cette licence';
export const EFFACER_LICENCE = 'Effacer la licence';

/** L'accueil : une ligne par rubrique, qui mène à ce qu'elle compte. */
export const licencesARenouveler = (rayon: Rayon, nombre: number): string => `${combien(nombre, NOMS[rayon])} dans tes vidéos, avec une licence expirée ou qui finit bientôt`;
