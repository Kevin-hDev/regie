// La typographie française, posée sur tout texte affiché : ceux de Régie comme les titres venus des fiches.
import { dit, langue } from '../langue/dire.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';

const INSECABLE = '\u00a0';
const UNITES = '%|°|s|min|h|ms|Ko|Mo|Go|KB|MB|GB|с|мин|ч|мс|КБ|МБ|ГБ|dB|px|vues?|janv\\.|févr\\.|mars|avr\\.|mai|juin|juil\\.|août|sept\\.|oct\\.|nov\\.|déc\\.';
const APRES_NOMBRE = new RegExp(`(\\d) (?=(?:${UNITES})(?![\\p{L}]))`, 'gu');
const HEURE = /(\d\u00a0h) (?=\d)/g;
const MINUTE = /(\d\u00a0min) (?=\d)/g;

/** Ses espaces devant « : » et « ? » sont propres au français ; un nombre reste avec son unité dans toutes les langues. */
export function fr(texte: string): string {
	const ponctue = langue() === 'fr' ? texte.replace(/ (?=[:;?!»])/g, INSECABLE).replace(/« /g, `«${INSECABLE}`) : texte;
	return ponctue
		.replace(APRES_NOMBRE, `$1${INSECABLE}`)
		.replace(HEURE, `$1${INSECABLE}`)
		.replace(MINUTE, `$1${INSECABLE}`);
}

/** Pour chercher sans accents, ni majuscules, ni lettres liées. */
export const pourChercher = (texte: string): string => texte.normalize('NFD').replace(/\p{M}/gu, '').replace(/[’ʼ]/g, "'").replace(/\s+/g, ' ').trim().toLowerCase().replace(/œ/g, 'oe').replace(/æ/g, 'ae');

export function contient(texte: string, recherche: string): boolean {
	const foin = pourChercher(texte);
	return pourChercher(recherche).split(' ').every((mot) => foin.includes(mot));
}

export const RESEAUX: Record<Reseau, string> = { tiktok: 'TikTok', instagram: 'Instagram', youtube: 'YouTube', facebook: 'Facebook', linkedin: 'LinkedIn', x: 'X', autre: dit('Autre réseau') };
