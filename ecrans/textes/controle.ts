// Le contrôle avant publication : la réponse, les points, ce qui a été trouvé et ce qui est attendu.
import type { Alerte } from '../plateforme/contrat/Alerte.ts';
import type { Compte } from '../plateforme/contrat/Compte.ts';
import type { Constat } from '../plateforme/contrat/Constat.ts';
import type { EtatPoint } from '../plateforme/contrat/EtatPoint.ts';
import { RESEAUX as SOURCES } from '../plateforme/contrat/reseaux.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import type { Sujet } from '../plateforme/contrat/Sujet.ts';
import type { Taille } from '../plateforme/contrat/Taille.ts';
import type { Verdict } from '../plateforme/contrat/Verdict.ts';
import { RESEAUX, combien } from './francais.ts';
import { duree, horloge } from './temps.ts';
import { FICHIERS } from './videos.ts';

export const nombre = (valeur: number): string => valeur.toLocaleString('fr-FR', { maximumFractionDigits: 1 }).replace('-', '−');
export const taille = ({ largeur, hauteur }: Taille): string => `${largeur} × ${hauteur}`;
export const nomReseau = (reseau: Reseau, compte: Compte | null): string => (reseau === 'autre' && compte?.autre.trim() ? compte.autre : RESEAUX[reseau]);

export const PRETE = 'Prête';
export const EN_COURS = 'Vérification en cours…';
export const PAS_VERIFIEE = 'Pas encore vérifiée';
export const ilManque = (restent: number): string => `Il manque ${combien(restent, 'chose')}`;
export const PRETE_RESEAU = 'prête';
export const EN_COURS_RESEAU = 'en cours…';
export const PAS_VERIFIEE_RESEAU = 'pas vérifiée';
export const restentReseau = (restent: number): string => combien(restent, 'chose');
export const OUVRIR = 'Ouvrir le volet Contrôle';
export const PAS_EN_COURS = "Le contrôle se fait sur une vidéo en cours. Choisis son étape en haut de l'écran pour la contrôler.";

export const MESURE = "Régie mesure l'image et le son.";
export const mesureA = (part: number): string => `Régie mesure l'image et le son : ${Math.round(part * 100)} %`;
export const MESURE_A_FAIRE = "L'image et le son n'ont pas encore été vérifiés.";
export const mesureRatee = (cause: string): string => `La vérification n'a pas abouti. ${cause}`;
export const SANS_CAUSE = "Régie n'a pas réussi à lire l'image ou le son de ce fichier. Vérifie qu'il se lit, puis recommence.";
export const VERIFIER = 'Vérifier';
export const ARRETER = 'Arrêter';

export const POUR_QUI = 'Pour qui';
export const COMPTE = 'Compte';
export const CHOISIR_COMPTE = 'Choisir un compte';
export const VERS_REGLAGES = 'Ajouter un compte';
export const DESTINATION_CHANGEE = 'Destination changée';
export const SANS_RESEAU_AU_COMPTE = "Ce compte n'a pas encore de réseau : ajoute-en dans les réglages.";

export const POINTS = 'Les points';
export const SUJETS: Record<Exclude<Sujet['type'], 'lecon'>, string> = {
	compte: 'Compte', fichier: 'Fichier de la vidéo', format: "Taille de l'image", duree: 'Durée', volume: 'Volume du son', figes: 'Images arrêtées', couverture: 'Couverture',
	legende: 'Légende', musique: 'Musique', credits: 'Crédits', zones: 'Texte caché par les boutons', retours: 'Retours',
};
export const LECON = 'Erreur à ne plus refaire';
export const surveille = (phrase: string): string => `${LECON} : ${phrase}`;
export const ETATS: Record<EtatPoint, string> = { a_regler: 'À régler', pas_verifie: 'Pas encore vérifié', ecarte: 'Laissé tel quel', bon: 'Vérifié' };
export const UNITES = "LUFS : le volume moyen, tel que l'oreille l'entend. dBTP : le point le plus fort du son ; trop près de 0, il grésille. −14 LUFS est le repère de Régie, pas une règle des réseaux.";

const liste = (codecs: string[]): string => (codecs.length === 0 ? '' : `, attendu ${codecs.map((codec) => codec.toUpperCase()).join(' ou ')}`);
const attendus = (reseau: Reseau, quoi: 'codecs_image' | 'codecs_son'): string => liste(SOURCES.find((connu) => connu.reseau === reseau)?.[quoi] ?? []);
export const imageArretee = (debut: number, fin: number): string => `Image arrêtée ${duree(fin - debut, { dixieme: true })}, de ${horloge(debut, { dixieme: true })} à ${horloge(fin, { dixieme: true })}`;

/** Au dixième quand les deux durées se liraient pareil. */
const dure = (trouvee: number, attendue: number): string =>
	`dure ${duree(trouvee, { dixieme: trouvee < 60 || duree(trouvee) === duree(attendue) })}, attendu ${duree(attendue, { dixieme: !Number.isInteger(attendue) })}`;

const enSuite = (phrase: string): string => phrase.charAt(0).toLowerCase() + phrase.slice(1);
type Dire<C> = (constat: C, reseau: (nom: Reseau) => string, alerte: (alerte: Alerte) => string) => string;
const CONSTATS: { [T in Constat['type']]: Dire<Extract<Constat, { type: T }>> } = {
	pas_mesure: () => 'Pas encore vérifié',
	a_regarder: () => "Pas encore vérifié : c'est à toi de regarder.",
	present: () => "Tu l'as vu dans cette vidéo : à corriger.",
	sans_compte: () => 'Aucun compte dans Régie. Sans lui, la taille, la durée et la légende ne se contrôlent pas.',
	compte_a_choisir: () => 'Choisis le compte où elle va sortir.',
	sans_reseau: () => 'Aucun réseau choisi : garde au moins un réseau.',
	fichier_absent: ({ etat }) => (etat === 'present' ? 'Le fichier est là, Régie doit le relire.' : `${FICHIERS[etat].nom}. ${FICHIERS[etat].quoiFaire}`),
	autre_taille: ({ reseau, largeur, hauteur, voulue }, nom) => `${nom(reseau)} : image de ${taille({ largeur, hauteur })}, attendu ${taille(voulue)}`,
	codec_image: ({ reseau, codec }, nom) => `${nom(reseau)} : image enregistrée en ${codec.toUpperCase()}${attendus(reseau, 'codecs_image')}`,
	codec_son: ({ reseau, codec }, nom) => `${nom(reseau)} : son enregistré en ${codec.toUpperCase()}${attendus(reseau, 'codecs_son')}`,
	trop_courte: ({ reseau, duree_s, min_s }, nom) => `${nom(reseau)} : ${dure(duree_s, min_s)} au moins`,
	trop_longue: ({ reseau, duree_s, max_s }, nom) => `${nom(reseau)} : ${dure(duree_s, max_s)} au plus`,
	sans_son: () => "La vidéo n'a pas de son.",
	niveau: ({ lufs, voulu, ecart }) => `Son à ${nombre(lufs)} LUFS, attendu ${nombre(voulu)} à ${nombre(ecart)} près`,
	crete: ({ crete_db, max_db }) => `Point le plus fort à ${nombre(crete_db)} dBTP, attendu ${nombre(max_db)} au plus`,
	fige: ({ debut_s, fin_s }) => imageArretee(debut_s, fin_s),
	sans_couverture: () => 'Aucune couverture posée.',
	forme_couverture: ({ largeur, hauteur, voulue }) => `Couverture de ${taille({ largeur, hauteur })}, attendu les proportions de ${taille(voulue)}`,
	sans_legende: ({ reseau }, nom) => `${nom(reseau)} : aucune légende écrite`,
	legende_longue: ({ reseau, longueur, max }, nom) => `${nom(reseau)} : légende de ${combien(longueur, 'caractère')}, attendu ${combien(max, 'caractère')} au plus`,
	musique_a_choisir: () => 'La musique reste à choisir, ou à dire « sans musique ».',
	musique_a_poser: () => "La musique choisie n'est pas dans la version finale : pose-la.",
	morceaux_inconnus: () => 'Elle a déjà sa musique, mais Régie ne sait pas laquelle : ses droits ne se vérifient pas.',
	morceau_retire: () => "Un de ses morceaux n'est plus dans ta bibliothèque : ses droits ne se vérifient plus.",
	morceau: ({ titre, alerte }, _, dire) => `« ${titre} » : ${enSuite(dire(alerte))}`,
	sans_credit: ({ reseau, credit }, nom) => `${nom(reseau)} : il manque dans la légende « ${credit} »`,
	retours_ouverts: ({ nombre: ouverts }) => `${combien(ouverts, 'retour')} à traiter`,
};
export const direConstat = (constat: Constat, reseau: (nom: Reseau) => string, alerte: (alerte: Alerte) => string): string => (CONSTATS[constat.type] as Dire<Constat>)(constat, reseau, alerte);

export const OUVRIR_VOLET = { musique: 'Ouvrir la musique', couverture: 'Ouvrir la couverture', legende: 'Ouvrir la légende', retours: 'Ouvrir les retours', fichiers: 'Voir le fichier' } as const;
export const REFAIRE_MESURE = 'Refaire la mesure';
export const REGARDER = 'Regarder';
export const PAS_LE_CAS = "Ce n'est pas le cas";
export const REVENUE = 'Elle est revenue';
export const VOIR_EXEMPLE = "Voir l'exemple";

export const LAISSER = 'Laisser tel quel';
export const laisser = (nom: string): string => `Laisser tel quel : ${nom}`;
export const RAISON = 'Pourquoi (facultatif)';
export const RAISON_AIDE = "Ta raison reste écrite avec le point, qui se reprend d'un clic.";
export const REPRENDRE = 'Reprendre';
export const reprendre = (nom: string): string => `Reprendre : ${nom}`;
export const JUGE: Record<Verdict, string> = { bon: 'Point vérifié', present: 'Point à régler', ecarte: 'Point laissé tel quel' };
export const POINT_REPRIS = 'Point repris';
