// Les mots de l'Accueil.
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import { combien } from './francais.ts';
import { jourLong } from './temps.ts';
import { retoursOuverts } from './videos.ts';

export const majuscule = (texte: string): string => texte.charAt(0).toUpperCase() + texte.slice(1);
export const aujourdhui = (): string => majuscule(jourLong(Date.now()));

export const RECENTES = 'Modifiées récemment';
export const TOUT_VOIR = 'Tout voir';
export const SANS_VIDEO = "Aucune vidéo pour l'instant. Ajoute le dossier où tu les ranges : tu verras ici celles à finir, ce qu'il leur manque, et les dernières modifiées.";

export const aTrier = (nombre: number): string => combien(nombre, 'vidéo à trier', 'vidéos à trier');
/** Un retour par vidéo : le nombre de vidéos n'apprendrait rien de plus. */
export const retours = (nombre: number, videos: number): string => (nombre === videos ? retoursOuverts(nombre) : `${retoursOuverts(nombre)} dans ${combien(videos, 'vidéo')}`);
export const dossiersAbsents = (noms: string[]): string => (noms.length === 1 ? `Le dossier « ${noms[0]} » est absent de cet ordinateur` : `${noms.length} dossiers de vidéos sont absents de cet ordinateur`);
export const fichesDeCote = (illisibles: number, conflits: number): string => [
	illisibles > 0 && combien(illisibles, 'fiche illisible', 'fiches illisibles'),
	conflits > 0 && combien(conflits, 'copie en conflit', 'copies en conflit'),
].filter(Boolean).join(', ');

export const SANS: Record<Exigence, string> = { video: 'sans vidéo', script: 'sans script', couverture: 'sans couverture', legende: 'sans légende', musique: 'avec la musique à régler', aucun_retour: 'avec des retours', controle: 'sans contrôle passé' };
