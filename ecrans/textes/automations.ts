// Les textes de la page « Automations ».
import { dit } from '../langue/dire.ts';
import type { Declencheur } from '../plateforme/contrat/Declencheur.ts';
import type { EtatAutomation } from '../plateforme/contrat/EtatAutomation.ts';
import type { GenreDeclencheur } from '../plateforme/contrat/GenreDeclencheur.ts';
import { jour, moment, type Instant } from './temps.ts';

export const ETATS: Record<EtatAutomation, string> = { en_service: dit('En service'), coupee: dit('Coupée'), brouillon: dit('Brouillon') };
/** Notée comme venant de Fewchat, mais le Fewchat connecté ne la montre pas. */
export const DISPARUE = dit('Pas dans Fewchat');
export const DECLENCHEURS: Record<GenreDeclencheur, string> = {
	commentaire: dit('Mot à commenter'), message_prive: dit('Mot à écrire en privé'), reponse_story: dit('Mot en réponse à une story'),
	mention: dit('Mot dans une mention'), bienvenue: dit("Mot d'un premier message"), autre: dit('Mot attendu'),
};
/** Sans mot, c'est l'événement qui la fait partir. */
const SANS_MOT: Record<GenreDeclencheur, string> = {
	commentaire: dit("N'importe quel commentaire"), message_prive: dit("N'importe quel message privé"), reponse_story: dit('Toute réponse à une story'),
	mention: dit('Une mention dans une story'), bienvenue: dit('Un premier contact'), autre: dit('Autre chose qu’un mot'),
};
export const DEPART = dit('Ce qui la fait partir');
export const DETAILS = { compte: dit('Compte'), etat: dit('État'), outil: dit('Outil'), abonnes: dit('Abonnés seulement'), envoyes: dit('Envoyée'), clics: dit('Bouton touché par'), creee: dit('Créée le'), verifiee: dit('Vérifiée le'), video: dit('Vidéo') };
export const fois = (nombre: number): string => dit`${nombre} fois`;
export const personnes = (nombre: number): string => dit`${nombre} {0#personne|personnes}`;
export const OUI = dit('Oui');
export const NON = dit('Non');
export const REPONSES = { une: dit('Réponse sous le commentaire'), plusieurs: dit("Réponses sous le commentaire, l'une au hasard") };
export const LIEN_ENVOYE = dit('Lien envoyé');
export const PUBLICATION = dit('Publication');
export const OUVRIR_PUBLICATION = dit('Ouvrir la publication');
export const OUVRIR_FEWCHAT = dit('Ouvrir dans Fewchat');
export const APERCU = dit("Fiche de l'automation");
export const LARGEUR_FICHE = dit('Largeur de la fiche');
export const RETIRER = dit('Retirer de la liste');
export const RETIREE = dit('Automation retirée de la liste');

export const depart = ({ genre, mots }: Declencheur): string => (mots.length === 0 ? SANS_MOT[genre] : mots.map((mot) => dit`« ${mot} »`).join(dit(', ')));
export const bouton = (texte: string): string => dit`Bouton : « ${texte} »`;
export const nomMessage = (rang: number, avecLien: boolean): string => (rang === 0 ? dit('Premier message') : avecLien ? dit('Message avec le lien') : dit`Message ${rang + 1}`);
export const resume = (enService: number, luLe: string | null, maintenant: Instant): string =>
	[enService === 0 ? dit('Aucune en service') : dit`${enService} en service`, luLe !== null && dit`Fewchat lu ${moment(luLe, maintenant)}`].filter(Boolean).join(dit(', '));

export const REMPLIR = dit('Remplir la liste');
export const VIDE = dit("Aucune automation ici pour l'instant. Deux façons de remplir la liste, au choix :");
export const IA = {
	texte: dit('Avec Fewchat, ManyChat ou un autre outil. Ton IA lit ce que tu as déjà et note tout ici. Régie ne demande aucun mot de passe.'),
	demande: dit("Note mes automations dans Régie. Ouvre d'abord son guide « automations ». Lis ensuite l'outil qui envoie mes messages privés (Fewchat, ManyChat ou un autre) et note chaque automation que tu y trouves. Ne change rien dans cet outil et ne tape aucun mot de passe : si tu n'y as pas accès, dis-le-moi et je me connecterai."),
};
export const FEWCHAT = {
	titre: dit('Connecter Fewchat'),
	texte: dit("Régie lit ton Fewchat elle-même, une fois par jour quand tu ouvres cette page. Elle ne peut rien y changer."),
	connecter: dit('Connecter'),
	connecte: dit('Fewchat est connecté'),
	terminee: dit("Fewchat n'est plus connecté"),
	jamaisLu: dit('Pas encore lu.'),
	lire: dit('Lire maintenant'),
	changer: dit('Changer la connexion'),
	reconnecter: dit('Connecter à nouveau'),
	deconnecter: dit('Déconnecter'),
	deconnexion: dit("Déconnecter retire d'ici ce qui vient de Fewchat et oublie la connexion. Rien ne change dans Fewchat."),
	deconnectee: dit('Fewchat déconnecté'),
	adresse: dit('Adresse de ton Fewchat'),
	adresseExemple: 'https://mon-fewchat.exemple.com',
	instagram: dit('Continuer avec Instagram'),
	instagramAide: dit("Une fenêtre s'ouvre sur ton Fewchat. Tu t'y connectes avec Instagram, puis elle se ferme toute seule. Ce sera à refaire tous les trois mois environ."),
	ou: dit('ou'),
	motDePasse: dit('Mot de passe'),
	motDePasseAide: dit("Celui de ta page d'administration. Si tu en as un second réservé à la lecture (REVIEW_PASSWORD), il suffit aussi, mais les chiffres resteront vides."),
	range: dit("La connexion se range dans le trousseau de cet ordinateur. Régie ne la montre pas à ton IA, mais un programme lancé dans ta session pourrait l'y lire."),
	sansAdresse: dit("Écris d'abord l'adresse de ton Fewchat."),
	sansMotDePasse: dit('Écris le mot de passe, ou continue avec Instagram.'),
	fenetre: dit("Connecte-toi dans la fenêtre qui s'ouvre. Pour abandonner, ferme-la."),
	lecture: dit('Régie lit tes automations une par une, compte environ une minute pour cent.'),
	fermable: dit('Tu peux fermer cette fenêtre, la connexion continue.'),
};
export const luLe = (le: string, maintenant: Instant): string => dit`Lu ${moment(le, maintenant)}.`;
export const jusquAu = (fin: string, finie: boolean): string => (finie ? dit`Connexion terminée le ${jour(fin)}.` : dit`Connecté jusqu'au ${jour(fin)}.`);
export const connectee = (nombre: number): string => dit`Fewchat connecté : ${nombre} {0#automation lue|automations lues}`;
