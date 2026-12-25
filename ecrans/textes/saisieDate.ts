// Un jour et une heure comme la personne les écrit : « 25 décembre », « 25/12/2026 », « 17:30 », « 17h30 ».
import { pourChercher } from './francais.ts';
import { ajouterMois, estJour, instantDe, midi, type Jour } from './jours.ts';
import { cleJour, heure } from './temps.ts';

/** Tel qu'écrit, avant d'être lu. */
export type Moment = { jour: string; heure: string };

export const HEURE_NOM = 'Heure';
export const HEURE_EXEMPLE = '17:30';
export const JOUR_EXEMPLE = '25 décembre';
export const CHOISIR_JOUR = 'Choisir dans un calendrier';
export const MOIS_AVANT = 'Mois précédent';
export const MOIS_APRES = 'Mois suivant';
const JOUR_VIDE = 'Choisis un jour, ou écris-le comme 31 décembre.';
export const JOUR_FAUX = "Cette date n'existe pas, ou Régie ne la comprend pas. Écris-la comme 31 décembre, ou 31/12/2027.";
const HEURE_FAUSSE = 'Écris une heure de 0:00 à 23:59, comme 17:30 ou 17h30.';
const HEURE_SAUTEE = "Cette heure n'existe pas ce jour-là : les horloges avancent d'une heure. Choisis une heure plus tard.";

const MOIS = ['janvier', 'fevrier', 'mars', 'avril', 'mai', 'juin', 'juillet', 'aout', 'septembre', 'octobre', 'novembre', 'decembre'];
const CHIFFRES = /^(\d{1,2})\/(\d{1,2})(?:\/(\d{4}))?$/;
const LETTRES = /^(?:(?:lun|mar|mer|jeu|ven|sam|dim)[a-z]*\.? )?(\d{1,2})(?:er)? ([a-z]{3,9})\.?(?: (\d{4}))?$/;
const HEURE = /^(\d{1,2})(?: ?[:h](?: ?(\d{2}))?)?$/;
const deux = (nombre: number | string) => String(nombre).padStart(2, '0');

/** De quel côté chercher un jour écrit sans année. */
export type Sens = 'avenir' | 'passe';
/** L'année commence ce nombre de mois avant aujourd'hui : le 16, « 15 juin » reste hier, et « 25 décembre » est le prochain. */
const RECUL_MOIS: Record<Sens, number> = { avenir: 1, passe: 11 };

/** Le jour écrit ; null s'il n'existe pas ou ne se comprend pas. */
export function lireJour(texte: string, sens: Sens = 'avenir', aujourdhui: Jour = cleJour(Date.now())): Jour | null {
	const propre = pourChercher(texte);
	const chiffres = CHIFFRES.exec(propre);
	const lu = chiffres ?? LETTRES.exec(propre);
	if (lu === null) return null;
	const [, quantieme, ecrit, annee] = lu;
	const possibles = chiffres ? [Number(ecrit)] : MOIS.flatMap((nom, rang) => (nom.startsWith(ecrit) ? [rang + 1] : []));
	if (possibles.length !== 1) return null;
	const cette = Number(aujourdhui.slice(0, 4));
	const debut = ajouterMois(aujourdhui, -RECUL_MOIS[sens]);
	const jours = (annee === undefined ? [cette - 1, cette, cette + 1] : [Number(annee)]).map((une) => `${une}-${deux(possibles[0])}-${deux(quantieme)}`).filter(estJour);
	return (annee === undefined ? jours.find((jour) => jour > debut) : jours[0]) ?? null;
}

const ECRIT = new Intl.DateTimeFormat('fr-FR', { weekday: 'short', day: 'numeric', month: 'long', year: 'numeric' });
/** « ven. 25 décembre 2026 » */
export const ecrireJour = (jour: Jour): string => ECRIT.format(midi(jour));

/** « 17:30 » ; null si cette heure n'existe pas ou ne se comprend pas. */
export function lireHeure(texte: string): string | null {
	const lu = HEURE.exec(pourChercher(texte));
	if (lu === null || Number(lu[1]) > 23 || Number(lu[2] ?? 0) > 59) return null;
	return `${deux(lu[1])}:${lu[2] ?? '00'}`;
}
/** « 17 h 30 » */
export const ecrireHeure = (lue: string): string => heure(`2000-01-01T${lue}`);

/** L'instant écrit, ou ce qui ne va pas, champ par champ. */
export function lireMoment({ jour, heure: ecrite }: Moment, sens?: Sens): { le: string } | { faux: Partial<Moment> } {
	const lu = lireJour(jour, sens);
	const lue = lireHeure(ecrite);
	if (lu === null || lue === null) return { faux: { ...(lu === null && { jour: jour.trim() === '' ? JOUR_VIDE : JOUR_FAUX }), ...(lue === null && { heure: HEURE_FAUSSE }) } };
	const le = instantDe(lu, lue);
	return le === null ? { faux: { heure: HEURE_SAUTEE } } : { le };
}
export const ecrireMoment = (le: string): Moment => ({ jour: ecrireJour(cleJour(le)), heure: heure(le) });
