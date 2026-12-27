// Des jours sans heure, en « 2026-12-24 », comme `cleJour`. Ils se comptent en temps universel, où un jour dure toujours
// 24 heures : le changement d'heure ne les décale pas.
import { premierJour } from '../langue/usages.ts';

export type Jour = string;
/** Ce qu'un calendrier montre d'un coup. */
export type Periode = 'mois' | 'semaine';

const date = (jour: Jour) => new Date(`${jour}T00:00:00Z`);
const cle = (instant: Date): Jour => instant.toISOString().slice(0, 10);

/** De 1900 à 2199 : au-delà, c'est une faute de frappe. */
export const estJour = (texte: string | null): texte is Jour => texte !== null && /^(19|2[01])\d\d-\d\d-\d\d$/.test(texte) && !Number.isNaN(date(texte).getTime()) && cle(date(texte)) === texte;

export function ajouterJours(jour: Jour, nombre: number): Jour {
	const suivant = date(jour);
	suivant.setUTCDate(suivant.getUTCDate() + nombre);
	return cle(suivant);
}

/** Le 31 d'un mois qui n'en a que 30 devient le 30. */
export function ajouterMois(jour: Jour, nombre: number): Jour {
	const [annee, mois, quantieme] = jour.split('-').map(Number);
	const dernier = new Date(Date.UTC(annee, mois + nombre, 0)).getUTCDate();
	return cle(new Date(Date.UTC(annee, mois - 1 + nombre, Math.min(quantieme, dernier))));
}

export const debutDeSemaine = (jour: Jour): Jour => ajouterJours(jour, -((date(jour).getUTCDay() - premierJour() + 7) % 7));
export const memeMois = (un: Jour, autre: Jour): boolean => un.slice(0, 7) === autre.slice(0, 7);

/** Les semaines entières qui montrent ce mois, ou les sept jours de cette semaine. */
export function joursAffiches(jour: Jour, periode: Periode): Jour[] {
	const premier = periode === 'mois' ? `${jour.slice(0, 8)}01` : jour;
	const fin = periode === 'mois' ? ajouterMois(premier, 1) : jour;
	const jours: Jour[] = [];
	for (let un = debutDeSemaine(premier); un < fin || jours.length % 7 !== 0 || jours.length === 0; un = ajouterJours(un, 1)) jours.push(un);
	return jours;
}

/** Le jour où mène une touche dans un calendrier ; undefined : elle n'y fait rien. */
export function jourVoisin(jour: Jour, touche: string): Jour | undefined {
	switch (touche) {
		case 'ArrowLeft': return ajouterJours(jour, -1);
		case 'ArrowRight': return ajouterJours(jour, 1);
		case 'ArrowUp': return ajouterJours(jour, -7);
		case 'ArrowDown': return ajouterJours(jour, 7);
		case 'Home': return debutDeSemaine(jour);
		case 'End': return ajouterJours(debutDeSemaine(jour), 6);
		case 'PageUp': return ajouterMois(jour, -1);
		case 'PageDown': return ajouterMois(jour, 1);
		default: return undefined;
	}
}

/** Un instant de ce jour, à l'heure de l'ordinateur : de quoi l'écrire avec les mots de `temps.ts`. */
export const midi = (jour: Jour): Date => new Date(`${jour}T12:00`);

const pourLeMoteur = (instant: Date): string => instant.toISOString().replace('.000Z', 'Z');

/** Ce jour-là, quand la pendule de l'ordinateur marque « 17:30 ». null : l'heure d'été l'a sautée. */
export function instantDe(jour: Jour, heure: string): string | null {
	const instant = new Date(`${jour}T${heure}`);
	return instant.getHours() === Number(heure.slice(0, 2)) && instant.getMinutes() === Number(heure.slice(3)) ? pourLeMoteur(instant) : null;
}

/** Le même moment de la journée, un autre jour. null : l'heure d'été l'a sauté ce jour-là. */
export function deplacerAu(le: string, jour: Jour): string | null {
	const [annee, mois, quantieme] = jour.split('-').map(Number);
	const instant = new Date(le);
	const avant = [instant.getHours(), instant.getMinutes()];
	instant.setFullYear(annee, mois - 1, quantieme);
	return instant.getHours() === avant[0] && instant.getMinutes() === avant[1] ? pourLeMoteur(instant) : null;
}
