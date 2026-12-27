// Les boutons des réseaux posés sur la vidéo : ce qu'ils cachent, et ce que Régie en sait.
import { dit } from '../langue/dire.ts';
import { jour, horloge } from './temps.ts';

export const TITRE = dit('Texte caché par les boutons');
export const AIDE = dit('Les parties rayées passent sous les boutons et les textes du réseau. Regarde si un mot ou un visage y est.');
export const RESEAU = dit('Réseau');
export const imageA = (instant: number): string => dit`Image à ${horloge(instant)}`;
export const luLe = (date: string): string => dit`Relevé le ${jour(`${date}T00:00`)} par Régie.`;
export const sansZones = (noms: string): string => dit`Régie ne sait pas où sont les boutons sur ${noms} : elle n'y dessine rien.`;
export const AUCUNE_IMAGE = dit('Aucune image à montrer pour ce fichier. Pose les zones sur la vidéo pour regarder.');
export const POSER = dit('Voir sur la vidéo');
export const enleverZones = (nom: string): string => dit`Enlever les zones de ${nom}`;
export const RIEN_DE_CACHE = dit("Rien n'est caché");
export const QUELQUE_CHOSE = dit('Quelque chose est caché');
export const PHRASE_REGLAGES = dit('Les réseaux posent leurs boutons et leurs textes sur ta vidéo. Régie connaît leur place et te montre ce qu\'ils cachent, dans le contrôle de chaque vidéo.');
export const NOTE_REGLAGES = dit('Les réseaux déplacent leurs boutons de temps en temps. En cas de doute, regarde ta vidéo dans leur appli.');
