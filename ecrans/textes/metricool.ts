// Les mots de Metricool : s'y connecter, le relire, et dire à quelle vidéo correspond une publication.
import { dit } from '../langue/dire.ts';
import type { PublicationVue } from '../plateforme/contrat/PublicationVue.ts';
import { moment, type Instant } from './temps.ts';

export const METRICOOL = 'Metricool';
export const IA = {
	texte: dit('Si ton IA a déjà accès à ton Metricool, elle le lit et note tout ici.'),
	demande: dit("Note dans Régie ce qu'il y a dans mon Metricool. Ouvre d'abord son guide « chiffres ». Lis ensuite dans Metricool mes publications programmées, celles qui sont sorties et leurs chiffres, puis note la date, le lien et les chiffres de chaque vidéo. Si tu ne sais pas à quelle vidéo correspond une publication, demande-le-moi. Ne change rien dans Metricool, et si tu n'y as pas accès, dis-le-moi."),
};
export const CONNECTER = dit('Connecter Metricool');
export const RELIE = {
	texte: dit("Régie lit ton Metricool elle-même. Elle remplit les dates de sortie, les liens et les chiffres de tes vidéos. Elle ne peut rien y publier ni y changer."),
	range: dit("Ton navigateur s'ouvre et tu acceptes sur la page de Metricool. La connexion se range dans le trousseau de cet ordinateur ; Régie ne voit pas ton mot de passe."),
	bouton: dit('Connecter'),
	enCours: dit("Accepte la connexion dans ton navigateur, puis reviens ici."),
	aNouveau: dit('Connecter à nouveau'),
	connecte: dit('Metricool est connecté'),
	terminee: dit("Metricool n'est plus connecté"),
	jamaisLu: dit('Pas encore lu.'),
	enLecture: dit('Régie lit Metricool…'),
	lire: dit('Lire maintenant'),
	deconnecter: dit('Déconnecter'),
	deconnexion: dit("Metricool est relu à l'ouverture de Régie, puis toutes les heures. Les chiffres viennent d'Instagram, de TikTok et de YouTube, avec environ un jour de retard."),
	deconnectee: dit('Metricool déconnecté. Ce qui est noté dans tes vidéos y reste.'),
};
export const luLe = (le: string, maintenant: Instant): string => dit`Lu ${moment(le, maintenant)}.`;
export const RIEN_DE_NEUF = dit('Metricool lu : rien de nouveau');
export const lu = (videos: number): string => dit`Metricool lu : ${videos} {0#vidéo mise à jour|vidéos mises à jour}`;

const publications = (nombre: number): string => dit`${nombre} {0#publication|publications}`;
export const aRelier = (nombre: number): string => dit`${publications(nombre)} à relier`;
export const pasParties = (nombre: number): string => dit`${publications(nombre)} pas ${nombre > 1 ? 'parties' : 'partie'}`;
/** Ce qui attend l'utilisateur, en une ligne ; vide quand rien n'attend. */
export const annonce = (relier: number, ratees: number): string => {
	const morceaux = [relier > 0 && aRelier(relier), ratees > 0 && pasParties(ratees)].filter((un) => un !== false);
	return morceaux.length === 0 ? '' : dit`Metricool : ${morceaux.join(dit(', '))}.`;
};
export const REGARDER = dit('Regarder');
export const TOUT_EST_RELIE = dit('Chaque publication est reliée à sa vidéo.');
export const RELIER_AIDE = dit("Régie croit reconnaître la vidéo, sans en être sûre. Dis-lui si c'est la bonne.");
/** Une date à venir qui manque au calendrier doit se voir sans ouvrir la liste. */
export const sansVideo = (lesquelles: PublicationVue[]): string => {
	const prevues = lesquelles.filter(({ reseaux }) => Object.values(reseaux).some(({ etat }) => etat === 'programmee')).length;
	return prevues > 0 ? dit`${lesquelles.length} {0#publication|publications} sans vidéo, dont ${prevues} {1#programmée|programmées}` : dit`${lesquelles.length} {0#publication|publications} sans vidéo`;
};
export const SANS_VIDEO_AIDE = dit("Tu n'as rien à faire. La vidéo n'est pas dans Régie, ou elle a déjà sa publication sur ce réseau. Si tu en reconnais une, choisis sa vidéo.");
export const VOIR_LA_LISTE = dit('Voir la liste');
export const REPLIER = dit('Replier');
export const PAS_PARTIES_AIDE = dit("Metricool n'a pas pu publier ce qui suit. La raison est dans Metricool, et c'est là-bas que ça se relance.");
export const SANS_TEXTE = dit('Publication sans texte');
export const quand = ({ le, reseaux }: PublicationVue, maintenant: Instant): string =>
	(Object.values(reseaux).some(({ etat }) => etat === 'en_ligne') ? dit`Sortie ${moment(le, maintenant)}` : dit`Prévue ${moment(le, maintenant)}`);
export const peutEtre = (titre: string): string => dit`Peut-être « ${titre} »`;
export const OUI = dit("C'est elle");
export const UNE_AUTRE = dit('Une autre');
export const CHOISIR = dit('Choisir la vidéo');
export const VOIR = dit('Voir la publication');
export const DE_COTE = dit('Mettre de côté');
/** Moins que toutes : deux propositions voulaient la même vidéo, l'utilisateur tranche ligne par ligne. */
export const accepter = (nombre: number, toutes: number): string => (toutes === 1 ? dit('Accepter la proposition') : nombre === toutes ? dit`Accepter les ${nombre} propositions` : dit`Accepter les ${nombre} propositions sans doublon`);
export const suivantes = (nombre: number): string => (nombre > 1 ? dit`Voir les ${nombre} suivantes` : dit('Voir la suivante'));
export const reliees = (nombre: number): string => dit`${nombre} {0#publication reliée|publications reliées}`;
export const misesDeCote = (nombre: number): string => dit`${nombre} {0#publication mise de côté|publications mises de côté}`;
export const LES_REVOIR = dit('Les revoir');
export const VIDEOS = dit('Vidéos');
