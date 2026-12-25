// La typographie française, posée sur tout texte affiché : ceux de Régie comme les titres venus des fiches.
const INSECABLE = '\u00a0';
const UNITES = '%|°|s|min|h|ms|Ko|Mo|Go|dB|px|vues?|janv\\.|févr\\.|mars|avr\\.|mai|juin|juil\\.|août|sept\\.|oct\\.|nov\\.|déc\\.';
const APRES_NOMBRE = new RegExp(`(\\d) (?=(?:${UNITES})(?![\\p{L}]))`, 'gu');
const HEURE = /(\d\u00a0h) (?=\d)/g;
const MINUTE = /(\d\u00a0min) (?=\d)/g;

export function fr(texte: string): string {
	return texte
		.replace(/ (?=[:;?!»])/g, INSECABLE)
		.replace(/« /g, `«${INSECABLE}`)
		.replace(APRES_NOMBRE, `$1${INSECABLE}`)
		.replace(HEURE, `$1${INSECABLE}`)
		.replace(MINUTE, `$1${INSECABLE}`);
}

/** « 1 vidéo », « 3 vidéos », « aucune vidéo ». */
export function combien(nombre: number, un: string, plusieurs = `${un}s`, aucun = `0 ${un}`): string {
	if (nombre === 0) return aucun;
	return fr(`${nombre.toLocaleString('fr-FR')} ${nombre > 1 ? plusieurs : un}`);
}

/** Pour chercher sans accents, ni majuscules, ni lettres liées. */
export const pourChercher = (texte: string): string => texte.normalize('NFD').replace(/\p{M}/gu, '').replace(/[’ʼ]/g, "'").replace(/\s+/g, ' ').trim().toLowerCase().replace(/œ/g, 'oe').replace(/æ/g, 'ae');

export function contient(texte: string, recherche: string): boolean {
	const foin = pourChercher(texte);
	return pourChercher(recherche).split(' ').every((mot) => foin.includes(mot));
}

const RESEAUX: Record<string, string> = { instagram: 'Instagram', tiktok: 'TikTok', youtube: 'YouTube' };
export const nomReseau = (reseau: string): string => RESEAUX[reseau] ?? reseau;
export const nomsReseaux = (reseaux: string[]): string => reseaux.map(nomReseau).join(', ');
