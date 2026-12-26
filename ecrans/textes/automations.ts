// Les textes de la page « Automations ».
import type { Declencheur } from '../plateforme/contrat/Declencheur.ts';
import type { EtatAutomation } from '../plateforme/contrat/EtatAutomation.ts';
import type { GenreDeclencheur } from '../plateforme/contrat/GenreDeclencheur.ts';
import { jour, moment, type Instant } from './temps.ts';

export const ETATS: Record<EtatAutomation, string> = { en_service: 'En service', coupee: 'Coupée', brouillon: 'Brouillon' };
/** Notée comme venant de Fewchat, mais le Fewchat connecté ne la montre pas. */
export const DISPARUE = 'Pas dans Fewchat';
export const DECLENCHEURS: Record<GenreDeclencheur, string> = {
	commentaire: 'Mot à commenter', message_prive: 'Mot à écrire en privé', reponse_story: 'Mot en réponse à une story',
	mention: 'Mot dans une mention', bienvenue: "Mot d'un premier message", autre: 'Mot attendu',
};
/** Sans mot, c'est l'événement qui la fait partir. */
const SANS_MOT: Record<GenreDeclencheur, string> = {
	commentaire: "N'importe quel commentaire", message_prive: "N'importe quel message privé", reponse_story: 'Toute réponse à une story',
	mention: 'Une mention dans une story', bienvenue: 'Un premier contact', autre: 'Autre chose qu’un mot',
};
export const DEPART = 'Ce qui la fait partir';
export const DETAILS = { compte: 'Compte', etat: 'État', outil: 'Outil', abonnes: 'Abonnés seulement', envoyes: 'Envoyée', clics: 'Bouton touché par', creee: 'Créée le', verifiee: 'Vérifiée le', video: 'Vidéo' };
export const fois = (nombre: number): string => `${nombre.toLocaleString('fr-FR')} fois`;
export const personnes = (nombre: number): string => `${nombre.toLocaleString('fr-FR')} ${nombre > 1 ? 'personnes' : 'personne'}`;
export const OUI = 'Oui';
export const NON = 'Non';
export const REPONSES = { une: 'Réponse sous le commentaire', plusieurs: "Réponses sous le commentaire, l'une au hasard" };
export const LIEN_ENVOYE = 'Lien envoyé';
export const PUBLICATION = 'Publication';
export const OUVRIR_PUBLICATION = 'Ouvrir la publication';
export const OUVRIR_FEWCHAT = 'Ouvrir dans Fewchat';
export const APERCU = "Fiche de l'automation";
export const LARGEUR_FICHE = 'Largeur de la fiche';
export const RETIRER = 'Retirer de la liste';
export const RETIREE = 'Automation retirée de la liste';

export const depart = ({ genre, mots }: Declencheur): string => (mots.length === 0 ? SANS_MOT[genre] : mots.map((mot) => `« ${mot} »`).join(', '));
export const bouton = (texte: string): string => `Bouton : « ${texte} »`;
export const nomMessage = (rang: number, avecLien: boolean): string => (rang === 0 ? 'Premier message' : avecLien ? 'Message avec le lien' : `Message ${rang + 1}`);
export const resume = (enService: number, luLe: string | null, maintenant: Instant): string =>
	`${enService === 0 ? 'Aucune en service' : `${enService} en service`}${luLe === null ? '' : `, Fewchat lu ${moment(luLe, maintenant)}`}`;

export const REMPLIR = 'Remplir la liste';
export const VIDE = "Aucune automation ici pour l'instant. Deux façons de remplir la liste, au choix :";
export const IA = {
	titre: 'Demander à ton IA',
	texte: 'Avec Fewchat, ManyChat ou un autre outil. Ton IA lit ce que tu as déjà et note tout ici. Régie ne demande aucun mot de passe.',
	copier: 'Copier la demande',
	demande: "Note mes automations dans Régie. Ouvre d'abord son guide « automations ». Lis ensuite l'outil qui envoie mes messages privés (Fewchat, ManyChat ou un autre) et note chaque automation que tu y trouves. Ne change rien dans cet outil et ne tape aucun mot de passe : si tu n'y as pas accès, dis-le-moi et je me connecterai.",
	reliee: "Ton IA n'est pas encore reliée à Régie ?",
	relier: 'La relier',
};
export const FEWCHAT = {
	titre: 'Connecter Fewchat',
	texte: "Régie lit ton Fewchat elle-même, une fois par jour quand tu ouvres cette page. Elle ne peut rien y changer.",
	connecter: 'Connecter',
	connecte: 'Fewchat est connecté',
	terminee: "Fewchat n'est plus connecté",
	jamaisLu: 'Pas encore lu.',
	lire: 'Lire maintenant',
	changer: 'Changer la connexion',
	reconnecter: 'Connecter à nouveau',
	deconnecter: 'Déconnecter',
	deconnexion: "Déconnecter retire d'ici ce qui vient de Fewchat et oublie la connexion. Rien ne change dans Fewchat.",
	deconnectee: 'Fewchat déconnecté',
	adresse: 'Adresse de ton Fewchat',
	adresseExemple: 'https://mon-fewchat.exemple.com',
	instagram: 'Continuer avec Instagram',
	instagramAide: "Une fenêtre s'ouvre sur ton Fewchat. Tu t'y connectes avec Instagram, puis elle se ferme toute seule. Ce sera à refaire tous les trois mois environ.",
	ou: 'ou',
	motDePasse: 'Mot de passe',
	motDePasseAide: "Celui de ta page d'administration. Si tu en as un second réservé à la lecture (REVIEW_PASSWORD), il suffit aussi, mais les chiffres resteront vides.",
	range: "La connexion se range dans le trousseau de cet ordinateur. Régie ne la montre pas à ton IA, mais un programme lancé dans ta session pourrait l'y lire.",
	sansAdresse: "Écris d'abord l'adresse de ton Fewchat.",
	sansMotDePasse: 'Écris le mot de passe, ou continue avec Instagram.',
	fenetre: "Connecte-toi dans la fenêtre qui s'ouvre. Pour abandonner, ferme-la.",
	lecture: 'Régie lit tes automations une par une, compte environ une minute pour cent.',
};
export const luLe = (le: string, maintenant: Instant): string => `Lu ${moment(le, maintenant)}.`;
export const jusquAu = (fin: string, finie: boolean): string => (finie ? `Connexion terminée le ${jour(fin)}.` : `Connecté jusqu'au ${jour(fin)}.`);
export const connectee = (nombre: number): string => `Fewchat connecté : ${nombre} ${nombre > 1 ? 'automations lues' : 'automation lue'}`;
