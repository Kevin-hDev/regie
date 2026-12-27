// Ce que l'écran montre de la bibliothèque, et dans quel ordre. Les réglages vivent dans l'adresse.
import { lieu } from '../../langue/dire.ts';
import { RECHERCHE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { Licence } from '../../plateforme/contrat/Licence.ts';
import { LICENCES } from '../../plateforme/contrat/licences.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import { TRIS } from '../../textes/bibliotheque.ts';
import { contient } from '../../textes/francais.ts';

export type Tri = keyof typeof TRIS;
export type Filtres = { mots: string; aRegler: boolean; aRenouveler: boolean; etiquettes: string[]; tri: Tri };

/** Une étiquette peut contenir une virgule, jamais un retour à la ligne : la règle du contrat l'interdit. */
export const parametreEtiquettes = (etiquettes: string[]): string => etiquettes.join('\n');

export function lireFiltres(parametres: URLSearchParams): Filtres {
	const tri = parametres.get('tri') ?? '';
	return {
		mots: (parametres.get('q') ?? '').slice(0, RECHERCHE_CARACTERES),
		aRegler: parametres.get('regler') === 'oui',
		aRenouveler: parametres.get('renouveler') === 'oui',
		etiquettes: (parametres.get('etiquettes') ?? '').split('\n').filter(Boolean),
		tri: Object.hasOwn(TRIS, tri) ? tri as Tri : 'titre',
	};
}

/** Tout ce qui cache des éléments ; le tri reste. */
export const SANS_FILTRE = { q: null, regler: null, renouveler: null, etiquettes: null };

export const nombreDeFiltres = ({ aRegler, aRenouveler, etiquettes }: Filtres): number => Number(aRegler) + Number(aRenouveler) + etiquettes.length;

/** Ce que l'accueil compte et ce que son lien montre : la même règle aux deux endroits. */
export const aRenouveler = ({ alertes, videos }: ElementVu): boolean => videos > 0 && alertes.some(({ type }) => type === 'expiree' || type === 'expire_bientot');

const NOMS = new Map<Licence, string>(LICENCES.map(({ licence, nom }) => [licence, nom]));
export const nomLicence = (licence: Licence): string => NOMS.get(licence) ?? licence;
const cherche = ({ titre, auteur, etiquettes, licence }: ElementVu): string => [titre, auteur, ...etiquettes, licence === null ? '' : nomLicence(licence)].join(' ');

const { compare } = new Intl.Collator(lieu(), { numeric: true });
const parTitre = (a: ElementVu, b: ElementVu) => compare(a.titre, b.titre);
const ORDRES: Record<Tri, (a: ElementVu, b: ElementVu) => number> = {
	titre: parTitre,
	ajout: (a, b) => b.cree_le.localeCompare(a.cree_le) || parTitre(a, b),
	duree: (a, b) => (b.mesures?.duree_s ?? -1) - (a.mesures?.duree_s ?? -1) || parTitre(a, b),
	videos: (a, b) => b.videos - a.videos || parTitre(a, b),
};

/** `garde` : celui-là reste, même hors du filtre. */
export function filtrer(elements: ElementVu[], rayon: Rayon, filtres: Filtres, garde: string | null = null): ElementVu[] {
	return elements.filter((element) => element.rayon === rayon && (element.id === garde || (
		(!filtres.aRegler || element.alertes.length > 0)
		&& (!filtres.aRenouveler || aRenouveler(element))
		&& filtres.etiquettes.every((etiquette) => element.etiquettes.includes(etiquette))
		&& (filtres.mots === '' || contient(cherche(element), filtres.mots)))))
		.sort(ORDRES[filtres.tri]);
}

/** Celles du rayon, et celles cochées dont le dernier élément est parti : il faut pouvoir les décocher. */
export const etiquettesDe = (elements: ElementVu[], rayon: Rayon, cochees: string[]): string[] =>
	[...new Set([...cochees, ...elements.filter((element) => element.rayon === rayon).flatMap(({ etiquettes }) => etiquettes)])].sort(compare);
