// Les mots du calendrier.
import { dit, lieu } from '../langue/dire.ts';
import { etatDe, type Sortie } from '../donnees/sorties.ts';
import { fr } from './francais.ts';
import { ajouterJours, debutDeSemaine, midi, type Jour, type Periode } from './jours.ts';
import { ETATS, nombreSorties, nomsReseaux } from './sorties.ts';
import { heure, jourLong, mois } from './temps.ts';

export const PERIODE = dit('Durée affichée');
export const PERIODES: Record<Periode, string> = { mois: dit('Mois'), semaine: dit('Semaine') };
export const AUJOURDHUI = dit("Aujourd'hui");
export const AVANT: Record<Periode, string> = { mois: dit('Mois précédent'), semaine: dit('Semaine précédente') };
export const APRES: Record<Periode, string> = { mois: dit('Mois suivant'), semaine: dit('Semaine suivante') };
export const VIDE = dit('Aucune sortie au calendrier. Clique sur un jour, ou sur « Poser une vidéo », pour choisir ce qui sort et quand.');
export const HEURE_SAUTEE = dit("Cette heure n'existe pas ce jour-là : les horloges avancent d'une heure. Ouvre la vidéo pour choisir une autre heure.");
export const EN_LIGNE_FIGEE = dit('Cette vidéo est déjà en ligne : sa sortie ne se déplace pas ici. Corrige-la dans son onglet « Sorties ».');

const SEMAINE = new Intl.DateTimeFormat(lieu(), { day: 'numeric', month: 'short' });
const SEMAINE_AN = new Intl.DateTimeFormat(lieu(), { day: 'numeric', month: 'short', year: 'numeric' });
/** « décembre 2026 », « 15–21 juin », « 28 déc. 2026 – 3 janv. 2027 » : l'année d'une semaine, quand ce n'est pas celle en cours. */
export function nomPeriode(jour: Jour, periode: Periode, aujourdhui: Jour): string {
	if (periode === 'mois') return mois(midi(jour));
	const [debut, fin] = [debutDeSemaine(jour), ajouterJours(debutDeSemaine(jour), 6)];
	const cetteAnnee = [debut, fin].every((un) => un.slice(0, 4) === aujourdhui.slice(0, 4));
	return fr((cetteAnnee ? SEMAINE : SEMAINE_AN).formatRange(midi(debut), midi(fin)));
}

/** Le bouton d'un jour, lu par un lecteur d'écran. */
export const poserLe = (jour: Jour, sorties: number): string => dit`${jourLong(midi(jour))}, ${nombreSorties(sorties)}. Poser une vidéo ce jour-là`;
export const autres = (nombre: number): string => dit`+ ${nombre} {0#autre|autres}`;
export const toutesLe = (jour: Jour): string => dit`Toutes les sorties, ${jourLong(midi(jour))}`;
/** « Titre, 17 h 30, TikTok, Instagram : prévue » */
export const direSortie = (sortie: Sortie, maintenant: number): string => dit`${sortie.video.titre}, ${heure(sortie.le)}, ${nomsReseaux(sortie.reseaux)} : ${ETATS[etatDe(sortie, maintenant)].toLowerCase()}`;
