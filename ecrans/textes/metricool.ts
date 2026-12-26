// Les mots de Metricool : s'y connecter, le relire, et dire à quelle vidéo correspond une publication.
import type { PublicationVue } from '../plateforme/contrat/PublicationVue.ts';
import { combien } from './francais.ts';
import { moment, type Instant } from './temps.ts';

export const METRICOOL = 'Metricool';
export const IA = {
	texte: 'Si ton IA a déjà accès à ton Metricool, elle le lit et note tout ici.',
	demande: "Note dans Régie ce qu'il y a dans mon Metricool. Ouvre d'abord son guide « chiffres ». Lis ensuite dans Metricool mes publications programmées, celles qui sont sorties et leurs chiffres, puis note la date, le lien et les chiffres de chaque vidéo. Si tu ne sais pas à quelle vidéo correspond une publication, demande-le-moi. Ne change rien dans Metricool, et si tu n'y as pas accès, dis-le-moi.",
};
export const CONNECTER = 'Connecter Metricool';
export const RELIE = {
	texte: "Régie lit ton Metricool elle-même. Elle remplit les dates de sortie, les liens et les chiffres de tes vidéos. Elle ne peut rien y publier ni y changer.",
	range: "Ton navigateur s'ouvre et tu acceptes sur la page de Metricool. La connexion se range dans le trousseau de cet ordinateur ; Régie ne voit pas ton mot de passe.",
	bouton: 'Connecter',
	enCours: "Accepte la connexion dans ton navigateur, puis reviens ici.",
	aNouveau: 'Connecter à nouveau',
	connecte: 'Metricool est connecté',
	terminee: "Metricool n'est plus connecté",
	jamaisLu: 'Pas encore lu.',
	enLecture: 'Régie lit Metricool…',
	lire: 'Lire maintenant',
	deconnecter: 'Déconnecter',
	deconnexion: "Régie relit Metricool quand tu ouvres le calendrier ou les chiffres, au plus une fois toutes les six heures. Les chiffres viennent d'Instagram, de TikTok et de YouTube, avec environ un jour de retard.",
	deconnectee: 'Metricool déconnecté. Ce qui est noté dans tes vidéos y reste.',
};
export const luLe = (le: string, maintenant: Instant): string => `Lu ${moment(le, maintenant)}.`;
export const RIEN_DE_NEUF = 'Metricool lu : rien de nouveau';
export const lu = (videos: number): string => `Metricool lu : ${combien(videos, 'vidéo mise à jour', 'vidéos mises à jour')}`;

const publications = (nombre: number): string => combien(nombre, 'publication');
export const aRelier = (nombre: number): string => `${publications(nombre)} à relier`;
export const pasParties = (nombre: number): string => `${publications(nombre)} pas ${nombre > 1 ? 'parties' : 'partie'}`;
/** Ce qui attend l'utilisateur, en une ligne ; vide quand rien n'attend. */
export const annonce = (relier: number, ratees: number): string => {
	const morceaux = [relier > 0 && aRelier(relier), ratees > 0 && pasParties(ratees)].filter((un) => un !== false);
	return morceaux.length === 0 ? '' : `Metricool : ${morceaux.join(', ')}.`;
};
export const REGARDER = 'Regarder';
export const TOUT_EST_RELIE = 'Chaque publication est reliée à sa vidéo.';
export const RELIER_AIDE = "Régie croit reconnaître la vidéo, sans en être sûre. Dis-lui si c'est la bonne.";
/** Une date à venir qui manque au calendrier doit se voir sans ouvrir la liste. */
export const sansVideo = (lesquelles: PublicationVue[]): string => {
	const prevues = lesquelles.filter(({ reseaux }) => Object.values(reseaux).some(({ etat }) => etat === 'programmee')).length;
	return `${publications(lesquelles.length)} sans vidéo${prevues > 0 ? `, dont ${combien(prevues, 'programmée')}` : ''}`;
};
export const SANS_VIDEO_AIDE = "Tu n'as rien à faire. La vidéo n'est pas dans Régie, ou elle a déjà sa publication sur ce réseau. Si tu en reconnais une, choisis sa vidéo.";
export const VOIR_LA_LISTE = 'Voir la liste';
export const REPLIER = 'Replier';
export const PAS_PARTIES_AIDE = "Metricool n'a pas pu publier ce qui suit. La raison est dans Metricool, et c'est là-bas que ça se relance.";
export const SANS_TEXTE = 'Publication sans texte';
export const quand = ({ le, reseaux }: PublicationVue, maintenant: Instant): string =>
	`${Object.values(reseaux).some(({ etat }) => etat === 'en_ligne') ? 'Sortie' : 'Prévue'} ${moment(le, maintenant)}`;
export const peutEtre = (titre: string): string => `Peut-être « ${titre} »`;
export const OUI = "C'est elle";
export const UNE_AUTRE = 'Une autre';
export const CHOISIR = 'Choisir la vidéo';
export const VOIR = 'Voir la publication';
export const DE_COTE = 'Mettre de côté';
/** Moins que toutes : deux propositions voulaient la même vidéo, l'utilisateur tranche ligne par ligne. */
export const accepter = (nombre: number, toutes: number): string => (toutes === 1 ? 'Accepter la proposition' : nombre === toutes ? `Accepter les ${nombre} propositions` : `Accepter les ${nombre} propositions sans doublon`);
export const suivantes = (nombre: number): string => (nombre > 1 ? `Voir les ${nombre} suivantes` : 'Voir la suivante');
export const reliees = (nombre: number): string => combien(nombre, 'publication reliée', 'publications reliées');
export const misesDeCote = (nombre: number): string => combien(nombre, 'publication mise de côté', 'publications mises de côté');
export const LES_REVOIR = 'Les revoir';
export const VIDEOS = 'Vidéos';
