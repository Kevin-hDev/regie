// Les habitudes de l'utilisateur : démarrage, notifications, semaine et heure, place, paroles.
import { dit } from '../langue/dire.ts';
import type { FormatHeure } from '../plateforme/contrat/FormatHeure.ts';
import type { PremierJour } from '../plateforme/contrat/PremierJour.ts';

export const DEMARRAGE = dit('Démarrage et fermeture');
export const OUVRIR_AVEC = dit("Ouvrir Régie avec l'ordinateur");
export const RESTER = dit('Laisser Régie tourner, fenêtre fermée');
export const RESTER_AIDE = dit("Elle continue de lire Metricool et de te prévenir. Pour la quitter vraiment : Cmd+Q sur Mac ; sous Windows, le menu de son icône, près de l'heure.");

export const NOTIFICATIONS = dit('Notifications');
export const NOTIFICATIONS_AIDE = dit("Régie te prévient seulement quand sa fenêtre n'est pas devant toi.");
export const NOTIFIER = [
	['notifier_questions', dit('Une IA te pose une question')],
	['notifier_travaux', dit('Un travail long se termine')],
	['notifier_sorties', dit("L'heure de sortie d'une vidéo arrive")],
	['notifier_version', dit('Une nouvelle version de Régie existe')],
] as const;
export const PAS_DEMANDE = dit("Ton ordinateur ne t'a pas encore demandé si Régie peut te prévenir.");
export const AUTORISER = dit('Autoriser les notifications');
export const REFUSEES = dit('Ton ordinateur bloque les notifications de Régie. Dans ses réglages, ouvre Notifications, choisis Régie et autorise-les.');

export const SEMAINE_ET_HEURE = dit('Semaine et heure');
export const PREMIER_JOUR = dit('Premier jour de la semaine');
export const FORMAT_HEURE = dit("Format de l'heure");
const SELON_LA_LANGUE = dit('Selon la langue');
export const JOURS: [PremierJour, string][] = [['selon_la_langue', SELON_LA_LANGUE], ['lundi', dit('Lundi')], ['samedi', dit('Samedi')], ['dimanche', dit('Dimanche')]];
export const FORMATS_HEURE: [FormatHeure, string][] = [['selon_la_langue', SELON_LA_LANGUE], ['h24', dit('24 heures (18:30)')], ['h12', dit('12 heures (6:30 PM)')]];

export const HEURE_HABITUELLE = dit('Heure de sortie habituelle');

export const LANGUE_PARLEE = dit('Langue parlée le plus souvent');
export const RECONNAITRE = dit('Laisser Régie la reconnaître');
export const LIGNES = dit('Longueur des lignes de sous-titres');
export const caracteres = (nombre: number): string => dit`${nombre} caractères`;
export const LONGUEURS: [number, string][] = [[20, dit('20 caractères (vidéo verticale)')], ...[28, 36, 42].map((nombre): [number, string] => [nombre, caracteres(nombre)])];
export const LIGNES_AIDE = dit('Les fichiers de sous-titres déjà enregistrés ne changent pas.');

export const PLACE = dit('Place sur le disque');
export const PLACE_AIDE = dit('Régie garde des images et des mesures pour aller plus vite. Au-delà de la limite, elle efface les plus anciennes : elle sait les refaire.');
export const PLACE_MAXIMALE = dit('Place maximale');
export const gigas = (nombre: number): string => dit`${nombre} Go`;
export const PLACES: [number, string][] = [1, 2, 5, 10, 20, 50].map((nombre) => [nombre, gigas(nombre)]);
