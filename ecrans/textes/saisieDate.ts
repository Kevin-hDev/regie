// Un jour et une heure comme la personne les écrit : « 25 décembre », « 25/12/2026 », « 17:30 », « 17h30 ».
import { dit, lieu } from '../langue/dire.ts';
import { cycleHeure } from '../langue/usages.ts';
import { pourChercher } from './francais.ts';
import { ajouterMois, estJour, instantDe, midi, type Jour } from './jours.ts';
import { cleJour, heure } from './temps.ts';

/** Tel qu'écrit, avant d'être lu. */
export type Moment = { jour: string; heure: string };

export const HEURE_NOM = dit('Heure');
export const HEURE_EXEMPLE = cycleHeure() === 'h12' ? '5:30 PM' : dit('17:30');
export const JOUR_EXEMPLE = dit('25 décembre');
export const CHOISIR_JOUR = dit('Choisir dans un calendrier');
export const MOIS_AVANT = dit('Mois précédent');
export const MOIS_APRES = dit('Mois suivant');
const JOUR_VIDE = dit('Choisis un jour, ou écris-le comme 31 décembre.');
export const JOUR_FAUX = dit("Cette date n'existe pas, ou Régie ne la comprend pas. Écris-la comme 31 décembre, ou 31/12/2027.");
export const HEURE_FAUSSE = dit('Écris une heure de 0:00 à 23:59, comme 17:30 ou 17h30.');
const HEURE_SAUTEE = dit("Cette heure n'existe pas ce jour-là : les horloges avancent d'une heure. Choisis une heure plus tard.");

/** Les façons de nommer un mois dans la langue de l'appli : « декабрь » seul, « декабря » après un jour, « дек. ». */
const FORMES_MOIS = ([{ month: 'long' }, { month: 'long', day: 'numeric' }, { month: 'short', day: 'numeric' }] as const).map((options) => new Intl.DateTimeFormat(lieu(), { ...options, timeZone: 'UTC' }));
const MOIS = Array.from({ length: 12 }, (_, rang) => FORMES_MOIS.map((forme) => pourChercher(forme.formatToParts(Date.UTC(2026, rang, 1)).find(({ type }) => type === 'month')?.value ?? '')));
/** Les Américains écrivent le mois d'abord ; en chinois l'année vient en tête, puis le mois. */
const MOIS_D_ABORD = lieu() === 'en-US' || lieu() === 'zh-TW';
const DEUX_NOMBRES = MOIS_D_ABORD ? '(?<mois>\\d{1,2})[/.-](?<jour>\\d{1,2})' : '(?<jour>\\d{1,2})[/.-](?<mois>\\d{1,2})';
const SEMAINE = '(?:\\p{L}{2,}\\.?,? )?';
const FORMES = [
	new RegExp(`^${DEUX_NOMBRES}(?:[/.-](?<annee>\\d{4}))?$`),
	/^(?<annee>\d{4})[/.-](?<mois>\d{1,2})[/.-](?<jour>\d{1,2})$/,
	/^(?:(?<annee>\d{4}) ?年 ?)?(?<mois>\d{1,2}) ?月 ?(?<jour>\d{1,2}) ?日?(?: ?\(?(?:週|周|星期).\)?)?$/,
	new RegExp(`^${SEMAINE}(?<jour>\\d{1,2})(?:er|st|nd|rd|th)? (?:de |of )?(?<nom>\\p{L}{3,})\\.?,?(?: (?:de )?(?<annee>\\d{4}))?(?: г\\.?)?$`, 'u'),
	new RegExp(`^${SEMAINE}(?<nom>\\p{L}{3,})\\.? (?<jour>\\d{1,2})(?:st|nd|rd|th)?(?:,? (?<annee>\\d{4}))?$`, 'u'),
];
const HEURE = /^(上午|下午)? ?(\d{1,2})(?: ?[:h](?: ?(\d{2}))?)?(?: ?([ap])\.? ?m\.?)?$/;
const deux = (nombre: number | string) => String(nombre).padStart(2, '0');

/** De quel côté chercher un jour écrit sans année. */
export type Sens = 'avenir' | 'passe';
/** L'année commence ce nombre de mois avant aujourd'hui : le 16, « 15 juin » reste hier, et « 25 décembre » est le prochain. */
const RECUL_MOIS: Record<Sens, number> = { avenir: 1, passe: 11 };

/** Le jour écrit ; null s'il n'existe pas ou ne se comprend pas. */
export function lireJour(texte: string, sens: Sens = 'avenir', aujourdhui: Jour = cleJour(Date.now())): Jour | null {
	const propre = pourChercher(texte);
	const lu = FORMES.map((forme) => forme.exec(propre)?.groups).find(Boolean);
	if (lu === undefined) return null;
	const { jour: quantieme, mois, nom, annee } = lu;
	const possibles = mois ? [Number(mois)] : MOIS.flatMap((noms, rang) => (noms.some((un) => un.startsWith(nom)) ? [rang + 1] : []));
	if (possibles.length !== 1) return null;
	const cette = Number(aujourdhui.slice(0, 4));
	const debut = ajouterMois(aujourdhui, -RECUL_MOIS[sens]);
	const jours = (annee === undefined ? [cette - 1, cette, cette + 1] : [Number(annee)]).map((une) => `${une}-${deux(possibles[0])}-${deux(quantieme)}`).filter(estJour);
	return (annee === undefined ? jours.find((jour) => jour > debut) : jours[0]) ?? null;
}

const ECRIT = new Intl.DateTimeFormat(lieu(), { weekday: 'short', day: 'numeric', month: 'long', year: 'numeric' });
/** « ven. 25 décembre 2026 » */
export const ecrireJour = (jour: Jour): string => ECRIT.format(midi(jour));

/** « 17:30 », aussi pour « 5:30 PM » ; null si cette heure n'existe pas ou ne se comprend pas. */
export function lireHeure(texte: string): string | null {
	const lu = HEURE.exec(pourChercher(texte));
	if (lu === null || Number(lu[2]) > 23 || Number(lu[3] ?? 0) > 59) return null;
	const [, chinoise, ecrite, minutes = '00', latine] = lu;
	const moitie = latine ?? (chinoise === undefined ? undefined : chinoise === '下午' ? 'p' : 'a');
	if (moitie && (Number(ecrite) < 1 || Number(ecrite) > 12)) return null;
	return `${deux(moitie ? (Number(ecrite) % 12) + (moitie === 'p' ? 12 : 0) : ecrite)}:${minutes}`;
}
/** « 17 h 30 », comme `heure` */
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
