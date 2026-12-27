// Le contrôle avant publication : la réponse, les points, ce qui a été trouvé et ce qui est attendu.
import { dit, lieu } from '../langue/dire.ts';
import type { Alerte } from '../plateforme/contrat/Alerte.ts';
import type { Compte } from '../plateforme/contrat/Compte.ts';
import type { Constat } from '../plateforme/contrat/Constat.ts';
import type { EtatPoint } from '../plateforme/contrat/EtatPoint.ts';
import { RESEAUX as SOURCES } from '../plateforme/contrat/reseaux.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import type { Sujet } from '../plateforme/contrat/Sujet.ts';
import type { Taille } from '../plateforme/contrat/Taille.ts';
import type { Verdict } from '../plateforme/contrat/Verdict.ts';
import { RESEAUX } from './francais.ts';
import { duree, horloge } from './temps.ts';
import { fichierAbsent } from './videos.ts';

export const nombre = (valeur: number): string => valeur.toLocaleString(lieu(), { maximumFractionDigits: 1 }).replace('-', '−');
export const taille = ({ largeur, hauteur }: Taille): string => `${largeur} × ${hauteur}`;
export const nomReseau = (reseau: Reseau, compte: Compte | null): string => (reseau === 'autre' && compte?.autre.trim() ? compte.autre : RESEAUX[reseau]);

export const PRETE = dit('Prête');
export const EN_COURS = dit('Vérification en cours…');
export const PAS_VERIFIEE = dit('Pas encore vérifiée');
export const ilManque = (restent: number): string => dit`Il manque ${restent} {0#chose|choses}`;
export const PRETE_RESEAU = dit('prête');
export const EN_COURS_RESEAU = dit('en cours…');
export const PAS_VERIFIEE_RESEAU = dit('pas vérifiée');
export const restentReseau = (restent: number): string => dit`${restent} {0#chose|choses}`;
export const OUVRIR = dit('Ouvrir le volet Contrôle');
export const PAS_EN_COURS = dit("Le contrôle se fait sur une vidéo en cours. Choisis son étape en haut de l'écran pour la contrôler.");

export const MESURE = dit("Régie mesure l'image et le son.");
export const mesureA = (part: number): string => dit`Régie mesure l'image et le son : ${Math.round(part * 100)} %`;
export const MESURE_A_FAIRE = dit("L'image et le son n'ont pas encore été vérifiés.");
export const mesureRatee = (cause: string): string => dit`La vérification n'a pas abouti. ${cause}`;
export const SANS_CAUSE = dit("Régie n'a pas réussi à lire l'image ou le son de ce fichier. Vérifie qu'il se lit, puis recommence.");
export const VERIFIER = dit('Vérifier');
export const ARRETER = dit('Arrêter');

export const POUR_QUI = dit('Pour qui');
export const COMPTE = dit('Compte');
export const CHOISIR_COMPTE = dit('Choisir un compte');
export const VERS_REGLAGES = dit('Ajouter un compte');
export const DESTINATION_CHANGEE = dit('Destination changée');
export const SANS_RESEAU_AU_COMPTE = dit("Ce compte n'a pas encore de réseau : ajoute-en dans les réglages.");

export const POINTS = dit('Les points');
export const SUJETS: Record<Exclude<Sujet['type'], 'lecon'>, string> = {
	compte: dit('Compte'), fichier: dit('Fichier de la vidéo'), format: dit("Taille de l'image"), duree: dit('Durée'), volume: dit('Volume du son'), figes: dit('Images arrêtées'), couverture: dit('Couverture'),
	legende: dit('Légende'), musique: dit('Musique'), credits: dit('Crédits'), zones: dit('Texte caché par les boutons'), retours: dit('Retours'),
};
export const LECON = dit('Erreur à ne plus refaire');
export const surveille = (phrase: string): string => dit`${LECON} : ${phrase}`;
export const ETATS: Record<EtatPoint, string> = { a_regler: dit('À régler'), pas_verifie: dit('Pas encore vérifié'), ecarte: dit('Laissé tel quel'), bon: dit('Vérifié') };
export const UNITES = dit("LUFS : le volume moyen, tel que l'oreille l'entend. dBTP : le point le plus fort du son ; trop près de 0, il grésille. −14 LUFS est le repère de Régie, pas une règle des réseaux.");

const liste = (codecs: string[]): string => (codecs.length === 0 ? '' : dit`, attendu ${codecs.map((codec) => codec.toUpperCase()).join(` ${dit('ou')} `)}`);
const attendus = (reseau: Reseau, quoi: 'codecs_image' | 'codecs_son'): string => liste(SOURCES.find((connu) => connu.reseau === reseau)?.[quoi] ?? []);
export const imageArretee = (debut: number, fin: number): string => dit`Image arrêtée ${duree(fin - debut, { dixieme: true })}, de ${horloge(debut, { dixieme: true })} à ${horloge(fin, { dixieme: true })}`;

/** Au dixième quand les deux durées se liraient pareil. */
const dure = (trouvee: number, attendue: number): string =>
	dit`dure ${duree(trouvee, { dixieme: trouvee < 60 || duree(trouvee) === duree(attendue) })}, attendu ${duree(attendue, { dixieme: !Number.isInteger(attendue) })}`;

const enSuite = (phrase: string): string => phrase.charAt(0).toLowerCase() + phrase.slice(1);
type Dire<C> = (constat: C, reseau: (nom: Reseau) => string, alerte: (alerte: Alerte) => string) => string;
const CONSTATS: { [T in Constat['type']]: Dire<Extract<Constat, { type: T }>> } = {
	pas_mesure: () => dit('Pas encore vérifié'),
	a_regarder: () => dit("Pas encore vérifié : c'est à toi de regarder."),
	present: () => dit("Tu l'as vu dans cette vidéo : à corriger."),
	sans_compte: () => dit('Aucun compte dans Régie. Sans lui, la taille, la durée et la légende ne se contrôlent pas.'),
	compte_a_choisir: () => dit('Choisis le compte où elle va sortir.'),
	sans_reseau: () => dit('Aucun réseau choisi : garde au moins un réseau.'),
	fichier_absent: ({ etat }) => fichierAbsent(etat),
	autre_taille: ({ reseau, largeur, hauteur, voulue }, nom) => dit`${nom(reseau)} : image de ${taille({ largeur, hauteur })}, attendu ${taille(voulue)}`,
	codec_image: ({ reseau, codec }, nom) => dit`${nom(reseau)} : image enregistrée en ${codec.toUpperCase()}${attendus(reseau, 'codecs_image')}`,
	codec_son: ({ reseau, codec }, nom) => dit`${nom(reseau)} : son enregistré en ${codec.toUpperCase()}${attendus(reseau, 'codecs_son')}`,
	trop_courte: ({ reseau, duree_s, min_s }, nom) => dit`${nom(reseau)} : ${dure(duree_s, min_s)} au moins`,
	trop_longue: ({ reseau, duree_s, max_s }, nom) => dit`${nom(reseau)} : ${dure(duree_s, max_s)} au plus`,
	sans_son: () => dit("La vidéo n'a pas de son."),
	niveau: ({ lufs, voulu, ecart }) => dit`Son à ${nombre(lufs)} LUFS, attendu ${nombre(voulu)} à ${nombre(ecart)} près`,
	crete: ({ crete_db, max_db }) => dit`Point le plus fort à ${nombre(crete_db)} dBTP, attendu ${nombre(max_db)} au plus`,
	fige: ({ debut_s, fin_s }) => imageArretee(debut_s, fin_s),
	sans_couverture: () => dit('Aucune couverture posée.'),
	forme_couverture: ({ largeur, hauteur, voulue }) => dit`Couverture de ${taille({ largeur, hauteur })}, attendu les proportions de ${taille(voulue)}`,
	sans_legende: ({ reseau }, nom) => dit`${nom(reseau)} : aucune légende écrite`,
	legende_longue: ({ reseau, longueur, max }, nom) => dit`${nom(reseau)} : légende de ${longueur} {1#caractère|caractères}, attendu ${max} {2#caractère|caractères} au plus`,
	musique_a_choisir: () => dit('La musique reste à choisir, ou à régler sur « Pas de musique ».'),
	musique_a_poser: () => dit("La musique choisie n'est pas dans la version finale : pose-la."),
	morceaux_inconnus: () => dit('Elle a déjà sa musique, mais Régie ne sait pas laquelle : ses droits ne se vérifient pas.'),
	morceau_retire: () => dit("Un de ses morceaux n'est plus dans ta bibliothèque : ses droits ne se vérifient plus."),
	morceau: ({ titre, alerte }, _, dire) => dit`« ${titre} » : ${enSuite(dire(alerte))}`,
	sans_credit: ({ reseau, credit }, nom) => dit`${nom(reseau)} : il manque dans la légende « ${credit} »`,
	retours_ouverts: ({ nombre: ouverts }) => dit`${ouverts} {0#retour|retours} à traiter`,
};
export const direConstat = (constat: Constat, reseau: (nom: Reseau) => string, alerte: (alerte: Alerte) => string): string => (CONSTATS[constat.type] as Dire<Constat>)(constat, reseau, alerte);

export const OUVRIR_VOLET = { musique: dit('Ouvrir la musique'), couverture: dit('Ouvrir la couverture'), legende: dit('Ouvrir la légende'), retours: dit('Ouvrir les retours'), fichiers: dit('Voir le fichier') } as const;
export const REFAIRE_MESURE = dit('Refaire la mesure');
export const REGARDER = dit('Regarder');
export const PAS_LE_CAS = dit("Ce n'est pas le cas");
export const REVENUE = dit('Elle est revenue');
export const VOIR_EXEMPLE = dit("Voir l'exemple");

export const LAISSER = dit('Laisser tel quel');
export const laisser = (nom: string): string => dit`Laisser tel quel : ${nom}`;
export const RAISON = dit('Pourquoi (facultatif)');
export const RAISON_AIDE = dit("Ta raison reste écrite avec le point, qui se reprend d'un clic.");
export const REPRENDRE = dit('Reprendre');
export const reprendre = (nom: string): string => dit`Reprendre : ${nom}`;
export const JUGE: Record<Verdict, string> = { bon: dit('Point vérifié'), present: dit('Point à régler'), ecarte: dit('Point laissé tel quel') };
export const POINT_REPRIS = dit('Point repris');
