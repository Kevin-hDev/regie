// Dates et durées, à l'heure de l'ordinateur.
import { fr } from './francais.ts';
import { ajouterJours } from './jours.ts';

const format = (options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat('fr-FR', options);
const JOUR = format({ day: 'numeric', month: 'short' });
const JOUR_AN = format({ day: 'numeric', month: 'short', year: 'numeric' });
const JOUR_SEMAINE = format({ weekday: 'short', day: 'numeric', month: 'short' });
const JOUR_SEMAINE_AN = format({ weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' });
const JOUR_COURT = format({ weekday: 'short' });
const JOUR_LONG = format({ weekday: 'long', day: 'numeric', month: 'long' });
const MOIS = format({ month: 'long', year: 'numeric' });
const CLE = new Intl.DateTimeFormat('en-CA', { year: 'numeric', month: '2-digit', day: '2-digit' });
const HEURE = new Intl.DateTimeFormat('en-GB', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });

export type Instant = string | number | Date;
const date = (instant: Instant) => new Date(instant);
export const estInstant = (instant: Instant): boolean => !Number.isNaN(date(instant).getTime());
const ecrire = (outil: Intl.DateTimeFormat) => (instant: Instant): string => (estInstant(instant) ? fr(outil.format(date(instant))) : 'date inconnue');

const autreAnnee = (instant: Instant, maintenant: Instant) => estInstant(instant) && cleJour(instant).slice(0, 4) !== cleJour(maintenant).slice(0, 4);
/** « 24 déc. », avec l'année quand ce n'est pas celle en cours. */
export const jour = (instant: Instant, maintenant: Instant = Date.now()): string => ecrire(autreAnnee(instant, maintenant) ? JOUR_AN : JOUR)(instant);
/** « jeu. 24 déc. », avec l'année quand ce n'est pas celle en cours. */
export const jourSemaine = (instant: Instant, maintenant: Instant = Date.now()): string => ecrire(autreAnnee(instant, maintenant) ? JOUR_SEMAINE_AN : JOUR_SEMAINE)(instant);
/** « lun. » */
export const jourCourt = ecrire(JOUR_COURT);
export const jourLong = ecrire(JOUR_LONG);
export const mois = ecrire(MOIS);

/** « 15 h 07 » */
export function heure(instant: Instant): string {
	if (!estInstant(instant)) return 'heure inconnue';
	const [heures, minutes] = HEURE.format(date(instant)).split(':');
	return `${Number(heures)}\u00a0h\u00a0${minutes}`;
}
export const jourHeure = (instant: Instant): string => (estInstant(instant) ? `${jour(instant)} à ${heure(instant)}` : 'date inconnue');

/** « aujourd'hui à 17 h 30 », « demain à 9 h 00 », « jeu. 31 déc. à 18 h 00 » */
export function moment(instant: Instant, maintenant: Instant): string {
	const proches = [[-1, 'hier'], [0, "aujourd'hui"], [1, 'demain']] as const;
	const proche = proches.find(([ecart]) => ajouterJours(cleJour(maintenant), ecart) === cleJour(instant))?.[1];
	return `${proche ?? jourSemaine(instant, maintenant)} à ${heure(instant)}`;
}

/** Le jour, en « 2026-12-24 » : sert à ranger, jamais à afficher. */
export const cleJour = (instant: Instant): string => CLE.format(date(instant));

/** « 1 min 03 », « 42 s » ; si dixieme, « 1 min 03,4 s », « 12,4 s ». Une seconde commencée ne compte pas, comme dans `horloge`. */
export function duree(secondes: number, { dixieme = false } = {}): string {
	const total = dixieme ? Math.round(secondes * 10) / 10 : Math.floor(secondes + 1e-6) || Math.round(secondes);
	if (total < 60) return `${total.toLocaleString('fr-FR', { minimumFractionDigits: dixieme ? 1 : 0 })}\u00a0s`;
	const ronde = `${Math.floor(total / 60)}\u00a0min\u00a0${String(Math.floor(total % 60)).padStart(2, '0')}`;
	return dixieme ? `${ronde},${Math.round(total * 10) % 10}\u00a0s` : ronde;
}

/** « 1:03 », « 1:03,4 » si dixieme, puis « 1:02:03 » dès une heure, ou partout quand la vidéo est longue. */
export function horloge(secondes: number, { dixieme = false, long = secondes >= 3600 } = {}): string {
	const dixiemes = Math.max(0, dixieme ? Math.round(secondes * 10) : Math.floor(secondes + 1e-6) * 10);
	const deux = (nombre: number) => String(nombre % 60).padStart(2, '0');
	const minutes = Math.floor(dixiemes / 600);
	const texte = `${long ? `${Math.floor(minutes / 60)}:${deux(minutes)}` : minutes}:${deux(Math.floor(dixiemes / 10))}`;
	return dixieme ? `${texte},${dixiemes % 10}` : texte;
}

/** « 4,2 Go », « 12 Mo », « 340 Ko », « 1 Ko » pour le moindre fichier qui n'est pas vide. */
export function poids(octets: number): string {
	const [valeur, unite] = octets >= 1e9 ? [octets / 1e9, 'Go'] : octets >= 1e6 ? [octets / 1e6, 'Mo'] : [octets > 0 ? Math.max(1, Math.floor(octets / 1e3)) : 0, 'Ko'];
	return `${valeur.toLocaleString('fr-FR', { maximumFractionDigits: valeur < 10 ? 1 : 0 })}\u00a0${unite}`;
}
