// Les mots de l'Accueil.
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import { combien } from './francais.ts';
import { nombreSorties } from './sorties.ts';
import { jourLong, moment } from './temps.ts';
import { retoursOuverts } from './videos.ts';

export const majuscule = (texte: string): string => texte.charAt(0).toUpperCase() + texte.slice(1);
export const aujourdhui = (maintenant: number): string => majuscule(jourLong(maintenant));

export const SEPT_JOURS = 'Dans les sept jours';
export const DERNIERES_SORTIES = 'Dernières sorties';
/** « 2 sorties, la prochaine demain à 17 h 30 » */
export const resumeSorties = (nombre: number, le: string, maintenant: number): string => (nombre === 1 ? `${nombreSorties(1)}, ${moment(le, maintenant)}` : `${nombreSorties(nombre)}, la prochaine ${moment(le, maintenant)}`);
export const RECENTES = 'Modifiées récemment';
export const TOUT_VOIR = 'Tout voir';
export const SANS_VIDEO = "Aucune vidéo pour l'instant. Crée la première, ou ajoute le dossier où tu ranges celles que tu as déjà. Tu verras ici celles à finir, ce qu'il leur manque, et les dernières modifiées.";

export const aTrier = (nombre: number): string => combien(nombre, 'vidéo à trier', 'vidéos à trier');
/** Un retour par vidéo : le nombre de vidéos n'apprendrait rien de plus. */
export const retours = (nombre: number, videos: number): string => (nombre === videos ? retoursOuverts(nombre) : `${retoursOuverts(nombre)} dans ${combien(videos, 'vidéo')}`);
export const dossiersAbsents = (noms: string[]): string => (noms.length === 1 ? `Le dossier « ${noms[0]} » est absent de cet ordinateur` : `${noms.length} dossiers de vidéos sont absents de cet ordinateur`);
export const fichesDeCote = (illisibles: number, conflits: number): string => [
	illisibles > 0 && combien(illisibles, 'fiche illisible', 'fiches illisibles'),
	conflits > 0 && combien(conflits, 'copie en conflit', 'copies en conflit'),
].filter(Boolean).join(', ');

export const SANS: Record<Exigence, string> = { video: 'sans vidéo', script: 'sans script', couverture: 'sans couverture', legende: 'sans légende', musique: 'avec la musique à régler', aucun_retour: 'avec des retours', controle: 'sans contrôle passé' };
