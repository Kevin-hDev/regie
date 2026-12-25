// Les mots du calendrier.
import { etatDe, type Sortie } from '../donnees/sorties.ts';
import { combien, fr } from './francais.ts';
import { ajouterJours, lundiDe, midi, type Jour, type Periode } from './jours.ts';
import { ETATS, nombreSorties, nomsReseaux } from './sorties.ts';
import { heure, jourLong, mois } from './temps.ts';

export const PERIODE = 'Durée affichée';
export const PERIODES: Record<Periode, string> = { mois: 'Mois', semaine: 'Semaine' };
export const AUJOURDHUI = "Aujourd'hui";
export const AVANT: Record<Periode, string> = { mois: 'Mois précédent', semaine: 'Semaine précédente' };
export const APRES: Record<Periode, string> = { mois: 'Mois suivant', semaine: 'Semaine suivante' };
export const VIDE = 'Aucune sortie au calendrier. Clique sur un jour, ou sur « Poser une vidéo », pour choisir ce qui sort et quand.';
export const HEURE_SAUTEE = "Cette heure n'existe pas ce jour-là : les horloges avancent d'une heure. Ouvre la vidéo pour choisir une autre heure.";
export const EN_LIGNE_FIGEE = 'Cette vidéo est déjà en ligne : sa sortie ne se déplace pas ici. Corrige-la dans son onglet « Sorties ».';

const SEMAINE = new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'short' });
const SEMAINE_AN = new Intl.DateTimeFormat('fr-FR', { day: 'numeric', month: 'short', year: 'numeric' });
/** « décembre 2026 », « 15–21 juin », « 28 déc. 2026 – 3 janv. 2027 » : l'année d'une semaine, quand ce n'est pas celle en cours. */
export function nomPeriode(jour: Jour, periode: Periode, aujourdhui: Jour): string {
	if (periode === 'mois') return mois(midi(jour));
	const [lundi, dimanche] = [lundiDe(jour), ajouterJours(lundiDe(jour), 6)];
	const cetteAnnee = [lundi, dimanche].every((un) => un.slice(0, 4) === aujourdhui.slice(0, 4));
	return fr((cetteAnnee ? SEMAINE : SEMAINE_AN).formatRange(midi(lundi), midi(dimanche)));
}

/** Le bouton d'un jour, lu par un lecteur d'écran. */
export const poserLe = (jour: Jour, sorties: number): string => `${jourLong(midi(jour))}, ${nombreSorties(sorties)}. Poser une vidéo ce jour-là`;
export const autres = (nombre: number): string => `+ ${combien(nombre, 'autre', 'autres')}`;
export const toutesLe = (jour: Jour): string => `Toutes les sorties, ${jourLong(midi(jour))}`;
/** « Titre, 17 h 30, TikTok, Instagram : prévue » */
export const direSortie = (sortie: Sortie, maintenant: number): string => `${sortie.video.titre}, ${heure(sortie.le)}, ${nomsReseaux(sortie.reseaux)} : ${ETATS[etatDe(sortie, maintenant)].toLowerCase()}`;
