// Les mots de l'Accueil.
import { dit, lieu } from '../langue/dire.ts';
import type { Exigence } from '../plateforme/contrat/Exigence.ts';
import { nombreSorties } from './sorties.ts';
import { jourLong, moment } from './temps.ts';
import { retoursOuverts } from './videos.ts';

export const majuscule = (texte: string): string => texte.charAt(0).toUpperCase() + texte.slice(1);
export const aujourdhui = (maintenant: number): string => majuscule(jourLong(maintenant));

export const SEPT_JOURS = dit('Dans les sept jours');
export const DERNIERES_SORTIES = dit('Dernières sorties');
/** « 2 sorties, la prochaine demain à 17 h 30 » */
export const resumeSorties = (nombre: number, le: string, maintenant: number): string => (nombre === 1 ? dit`${nombreSorties(1)}, ${moment(le, maintenant)}` : dit`${nombreSorties(nombre)}, la prochaine ${moment(le, maintenant)}`);
export const RECENTES = dit('Modifiées récemment');
export const TOUT_VOIR = dit('Tout voir');
export const SANS_VIDEO = dit("Aucune vidéo pour l'instant. Crée la première, ou ajoute le dossier où tu ranges celles que tu as déjà. Tu verras ici celles à finir, ce qu'il leur manque, et les dernières modifiées.");
/** « 3 sans couverture » */
export const nombreSans = (nombre: number, quoi: Exigence): string => `${nombre.toLocaleString(lieu())} ${SANS[quoi]}`;

export const aTrier = (nombre: number): string => dit`${nombre} {0#vidéo à trier|vidéos à trier}`;
/** Un retour par vidéo : le nombre de vidéos n'apprendrait rien de plus. */
export const retours = (nombre: number, videos: number): string => (nombre === videos ? retoursOuverts(nombre) : dit`${retoursOuverts(nombre)} dans ${videos} {1#vidéo|vidéos}`);
export const dossiersAbsents = (noms: string[]): string => (noms.length === 1 ? dit`Le dossier « ${noms[0]} » est absent de cet ordinateur` : dit`${noms.length} dossiers de vidéos sont absents de cet ordinateur`);
export const fichesDeCote = (illisibles: number, conflits: number): string => [
	illisibles > 0 && dit`${illisibles} {0#fiche illisible|fiches illisibles}`,
	conflits > 0 && dit`${conflits} {0#copie en conflit|copies en conflit}`,
].filter(Boolean).join(dit(', '));

export const SANS: Record<Exigence, string> = { video: dit('sans vidéo'), script: dit('sans script'), couverture: dit('sans couverture'), legende: dit('sans légende'), musique: dit('avec la musique à régler'), aucun_retour: dit('avec des retours'), controle: dit('sans contrôle passé') };
