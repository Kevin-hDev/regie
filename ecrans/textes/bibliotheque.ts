// Les mots de la bibliothèque : Musiques, Bruitages, Images.
import { dit, enSuite } from '../langue/dire.ts';
import type { Alerte } from '../plateforme/contrat/Alerte.ts';
import type { ContentId } from '../plateforme/contrat/ContentId.ts';
import type { Rayon } from '../plateforme/contrat/Rayon.ts';
import type { Refuse } from '../plateforme/contrat/Refuse.ts';
import type { Reglee } from '../plateforme/contrat/Reglee.ts';
import { TITRES } from './ecrans.ts';
import { jour } from './temps.ts';

type MotsRayon = { titre: string; nombre: (nombre: number) => string; rechercher: string; vide: string; choisi: string };
export const RAYONS: Record<Rayon, MotsRayon> = {
	musique: { titre: TITRES.musiques, nombre: (nombre) => (nombre === 0 ? dit('aucun morceau') : dit`${nombre} {0#morceau|morceaux}`), rechercher: dit('Rechercher une musique'), vide: dit("Aucune musique pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre."), choisi: dit('Musique choisie') },
	bruitage: { titre: TITRES.bruitages, nombre: (nombre) => (nombre === 0 ? dit('aucun bruitage') : dit`${nombre} {0#bruitage|bruitages}`), rechercher: dit('Rechercher un bruitage'), vide: dit("Aucun bruitage pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre."), choisi: dit('Bruitage choisi') },
	voix: { titre: TITRES.voix, nombre: (nombre) => (nombre === 0 ? dit('aucune voix') : dit`${nombre} voix`), rechercher: dit('Rechercher une voix'), vide: dit("Aucune voix pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre."), choisi: dit('Voix choisie') },
	image: { titre: TITRES.images, nombre: (nombre) => (nombre === 0 ? dit('aucune image') : dit`${nombre} {0#image|images}`), rechercher: dit('Rechercher une image'), vide: dit("Aucune image pour l'instant. Ajoute un fichier, ou dépose-le sur la fenêtre."), choisi: dit('Image choisie') },
};

/** Un jour sans heure : lu tel quel, il serait celui de Londres, et la veille en Amérique. */
export const leJour = (date: string): string => jour(`${date}T00:00`);

/** « 25 déc. » porte déjà son point. */
const finir = (phrase: string): string => (phrase.endsWith('.') ? phrase : `${phrase}.`);

/** `nom` tient sur la ligne de la liste ; `phrase` explique, dans la fiche. */
type Mots = { nom: string; phrase: string };
const dansJours = (jours: number): string => (jours === 0 ? dit("aujourd'hui") : jours === 1 ? dit('demain') : dit`dans ${jours} jours`);
export const ALERTES: { [T in Alerte['type']]: (alerte: Extract<Alerte, { type: T }>) => Mots } = {
	fichier_absent: () => ({ nom: dit('Fichier absent'), phrase: dit("Le fichier n'est plus dans le dossier de Régie. Remets-le à sa place, ou retire-le de la bibliothèque.") }),
	reclamation_ouverte: () => ({ nom: dit('Réclamation ouverte'), phrase: dit("Quelqu'un réclame des droits, et ce n'est pas encore réglé.") }),
	expiree: ({ le }) => ({ nom: dit('Licence expirée'), phrase: finir(dit`Dernier jour de la licence : ${leJour(le)}`) }),
	licence_a_completer: () => ({ nom: dit('Licence à compléter'), phrase: dit("Sans licence notée, Régie ne peut pas te dire ce qu'elle demande.") }),
	expire_bientot: ({ le, jours }) => ({ nom: dit`Expire ${dansJours(jours)}`, phrase: dit`Dernier jour de la licence : ${leJour(le)}, ${dansJours(jours)}.` }),
	modification_interdite: () => ({ nom: dit('Ne se modifie pas'), phrase: dit('La licence notée interdit de diffuser une version modifiée. Une musique posée sous une voix en est une.') }),
	non_commercial: () => ({ nom: dit('Non commercial'), phrase: dit("La licence notée interdit l'usage commercial.") }),
	sans_preuve: () => ({ nom: dit('Preuve à ajouter'), phrase: dit("Rien ne montre encore que tu as cette licence. Ajoute la facture, le contrat ou le message de l'auteur.") }),
	credit_incomplet: () => ({ nom: dit('Crédit incomplet'), phrase: dit("La licence notée demande de citer l'auteur : il manque son nom ou le lien.") }),
	content_id: () => ({ nom: dit('Content ID'), phrase: dit('Ce son est inscrit à Content ID : le réseau peut signaler ta vidéo, même quand la licence est respectée.') }),
};
/** Ce que la ligne tait : les autres alertes. */
export const autresAlertes = (nombre: number): string => `+${nombre}`;

export const AJOUTER = dit('Ajouter');
export const COPIE_EN_COURS = dit('Copie en cours…');
export const TRIER_PAR = dit('Trier par');
export const TRIS = { titre: dit('Titre'), ajout: dit("Date d'ajout"), duree: dit('Durée'), videos: dit('Nombre de vidéos') };
export const A_REGLER = dit('À régler');
export const A_RENOUVELER = dit('Licence à renouveler, déjà en vidéo');
export const FILTRE_ETIQUETTES = dit('Étiquettes');
export const VIDE_FILTRE = dit('Rien ne correspond.');
export const LARGEUR_FICHE = dit('Largeur de la fiche');
export const nombreVideos = (nombre: number): string => dit`${nombre} {0#vidéo|vidéos}`;

// Ajouter des fichiers
const AJOUTES: Record<Rayon, (nombre: number) => string> = {
	musique: (nombre) => dit`${nombre} {0#musique ajoutée|musiques ajoutées}.`,
	bruitage: (nombre) => dit`${nombre} {0#bruitage ajouté|bruitages ajoutés}.`,
	voix: (nombre) => dit`${nombre} voix {0#ajoutée|ajoutées}.`,
	image: (nombre) => dit`${nombre} {0#image ajoutée|images ajoutées}.`,
};
const DEJA = (nombre: number): string => (nombre === 1 ? dit('1 fichier y était déjà.') : dit`${nombre} fichiers y étaient déjà.`);
/** ailleurs : le rayon où se trouve déjà le seul fichier donné, quand ce n'est pas celui-ci. */
export function bilanAjout(rayon: Rayon, { ajoutes, dejaLa, refuses, ailleurs }: { ajoutes: number; dejaLa: number; refuses: Refuse[]; ailleurs?: Rayon }): string {
	return enSuite(
		ajoutes > 0 && AJOUTES[rayon](ajoutes),
		dejaLa > 0 && (ajoutes > 0 ? DEJA(dejaLa) : dejaLa > 1 ? dit`Ces ${dejaLa} fichiers sont déjà dans ta bibliothèque.` : ailleurs ? dit`Ce fichier est déjà dans ta bibliothèque, rubrique ${RAYONS[ailleurs].titre}.` : dit('Ce fichier est déjà dans ta bibliothèque.')),
		refuses.length === 1 && dit`« ${refuses[0].nom} » n'a pas été ajouté : ${refuses[0].message}`,
		refuses.length > 1 && dit`${refuses.length} fichiers refusés.`,
	);
}
export const REFUSES = dit('Fichiers refusés');

// La fiche
export const IL_MANQUE = dit('À noter');
export const COMPLETER = { licence: dit('Choisir la licence'), auteur: dit("Noter l'auteur"), lien: dit('Noter la source'), preuve: dit('Ajouter une preuve') };
export const modifier = (quoi: string): string => dit`Modifier : ${quoi}`;
export const CHAMPS = { titre: dit('Titre'), auteur: dit('Auteur'), lien: dit('Source'), credit: dit('Crédit') };
export const NOTES = { titre: dit('Titre changé.'), auteur: dit('Auteur noté.'), lien: dit('Source notée.'), credit: dit('Crédit changé.'), rayon: dit('Changé de rubrique.'), etiquettes: dit('Étiquettes changées.'), licence: dit('Licence notée.'), content_id: dit('Content ID noté.') };
export const NON_NOTE = dit('Pas noté');
export const NON_NOTEE = dit('Pas notée');
export const SANS_AUTEUR = dit('Auteur pas noté');
export const POUR_NOTER = dit('Ajoute-le pour noter son auteur et sa licence.');
export const EXEMPLE_LIEN = 'https://…';
const LU_LE = dit('Texte lu par Régie le');
export const DETAILS = { duree: dit('Durée'), dimensions: dit('Dimensions'), contentId: dit('Content ID'), licence: dit('Licence'), fin: dit('Dernier jour'), luLe: LU_LE, source: dit('Source'), rayon: dit('Rubrique'), ajoute: dit('Ajouté le') };
export const AIDE_CONTENT_ID = dit('Content ID est un registre de sons protégés. Quand un son y est inscrit, un réseau comme YouTube le reconnaît tout seul et peut signaler ou bloquer la vidéo.');
export const CONTENT_ID: Record<ContentId, string> = { oui: dit('Inscrit'), non: dit('Pas inscrit'), inconnu: dit('À vérifier') };
export const dimensions = (largeur: number, hauteur: number): string => `${largeur} × ${hauteur}`;
export const IMAGE_ILLISIBLE = dit("Cette image ne se montre pas ici. Son fichier n'a pas bougé.");
export const SON_ILLISIBLE = dit('Ce son ne se lit pas ici.');
export const PLACE = dit('Place');
export const ecouter = (titre: string): string => dit`Écouter ${titre}`;
export const ETIQUETTES = dit('Étiquettes');
export const AJOUTER_ETIQUETTE = dit('Ajouter une étiquette');
export const ETIQUETTES_PLEINES = dit("C'est le maximum d'étiquettes.");
export const retirerEtiquette = (nom: string): string => dit`Retirer l'étiquette ${nom}`;
export const OU_IL_SERT = dit('Où il sert');
export const NULLE_PART = dit("Dans aucune vidéo pour l'instant.");
export const RETIRER = dit('Retirer de la bibliothèque');
export const retire = (titre: string): string => dit`« ${titre} » est retiré de la bibliothèque.`;
export const RETRAIT_REFUSE = dit('Encore dans une vidéo');

// Le crédit
export const CREDIT = dit('Crédit à recopier');
export const LE_CREDIT = dit('le crédit');
export const REVENIR_CREDIT = dit('Revenir à celui de Régie');
export const AIDE_CREDIT = dit('Entrée pour garder, Échap pour laisser tomber.');
export const SANS_CREDIT: Record<Reglee, string> = { oui: dit("La licence notée demande de citer l'auteur. Note son nom et la source : Régie écrira la phrase."), non: dit("La licence notée ne demande pas de citer l'auteur."), a_verifier: dit("Regarde dans ta licence si l'auteur doit être cité.") };

// Les preuves
export const PREUVES = dit('Preuves');
export const SANS_PREUVE = dit('Aucun fichier. Une facture, un contrat ou une capture de la page suffit.');
export const PREUVES_PLEINES = dit("C'est le maximum de preuves pour un même élément.");
export const ABIMEE = dit('Abîmée');
export const PREUVE_ABIMEE = dit("Le fichier a changé ou disparu depuis son ajout. Retire-le, puis ajoute l'original.");
export const PREUVE_AJOUTEE = (nombre: number): string => (nombre === 1 ? dit('Preuve ajoutée.') : dit`${nombre} preuves ajoutées.`);
export const PREUVE_RETIREE = dit('Preuve retirée.');
export const retirerPreuve = (nom: string): string => dit`Retirer la preuve ${nom}`;
export const montrerPreuve = (nom: string): string => dit`Montrer la preuve ${nom}`;
export const DOSSIER_PREUVE = dit('Dossier de preuve');
export const dossierEcrit = (nom: string, lieu: string): string => dit`« ${nom} » est écrit dans « ${lieu} ».`;

// Les réclamations
export const RECLAMATIONS = dit('Réclamations');
export const SANS_RECLAMATION = dit('Aucune.');
export const NOTER_RECLAMATION = dit('Noter une réclamation');
export const RECLAMATION_TEXTE = dit("Ce qu'on te demande");
export const RECLAMATION_EXEMPLE = dit('Le message reçu, ou ce que le réseau affiche');
export const RECLAMATION_VIDE = dit("Écris d'abord ce qu'on te demande.");
export const RECLAMATION_RESEAU = dit('Réseau');
export const RECLAMATION_VIDEO = dit('Vidéo concernée');
export const PAS_PRECISE = dit('Pas précisé');
export const RECLAMATION_NOTEE = dit('Réclamation notée.');
export const RECLAMATION_RETIREE = dit('Réclamation retirée.');
export const reglee = (oui: boolean): string => (oui ? dit('Réglée') : dit('Ouverte'));
export const REGLER = dit('Marquer réglée');
export const ROUVRIR = dit('Rouvrir');
export const changee = (oui: boolean): string => (oui ? dit('Réclamation réglée.') : dit('Réclamation rouverte.'));
export const RETIRER_RECLAMATION = dit('Retirer');
export const NOTER = dit('Noter');

// La licence
export const LICENCE = dit('Licence');
export const LICENCES_CONNUES = dit('Licences');
export const CHOISIR_LICENCE = dit("Choisis une licence pour lire ce qu'elle demande.");
export const CE_QU_ELLE_DEMANDE = { citer: dit("Citer l'auteur"), commercial: dit('Usage commercial permis'), modifier: dit('Modification permise') };
export const REPONSES: Record<Reglee, string> = { oui: dit('Oui'), non: dit('Non'), a_verifier: dit('À vérifier') };
export const TEXTE_OFFICIEL = dit('Ouvrir le texte officiel');
export const VERSION_LUE = dit('Régie a lu la version 4.0. Une autre version a son propre texte : vérifie-le.');
export const luLe = (date: string): string => finir(dit`${LU_LE} ${leJour(date)}`);
export const VERSION = dit('Version');
export const PRECISION = { exigee: dit('Nom de la licence'), libre: dit('Précision (facultatif)') };
export const PRECISION_EXEMPLE = { exigee: dit('Comme sur la page du fichier'), libre: dit("Numéro de commande, nom de l'offre") };
export const PRECISION_VIDE = dit('Écris le nom de cette licence.');
export const FIN = dit('Dernier jour de la licence (facultatif)');
export const NOTER_LICENCE = dit('Noter cette licence');
export const EFFACER_LICENCE = dit('Effacer la licence');

/** L'accueil : une ligne par rubrique, qui mène à ce qu'elle compte. */
export const licencesARenouveler = (rayon: Rayon, nombre: number): string => {
	switch (rayon) {
		case 'musique': return dit`${nombre} {0#musique|musiques} dans tes vidéos, avec une licence expirée ou qui finit bientôt`;
		case 'bruitage': return dit`${nombre} {0#bruitage|bruitages} dans tes vidéos, avec une licence expirée ou qui finit bientôt`;
		case 'voix': return dit`${nombre} voix dans tes vidéos, avec une licence expirée ou qui finit bientôt`;
		case 'image': return dit`${nombre} {0#image|images} dans tes vidéos, avec une licence expirée ou qui finit bientôt`;
	}
};
