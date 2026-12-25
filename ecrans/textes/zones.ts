// Les boutons des réseaux posés sur la vidéo : ce qu'ils cachent, et ce que Régie en sait.
import { jour, horloge } from './temps.ts';

export const TITRE = 'Texte caché par les boutons';
export const AIDE = 'Les parties rayées passent sous les boutons et les textes du réseau. Regarde si un mot ou un visage y est.';
export const RESEAU = 'Réseau';
export const imageA = (instant: number): string => `Image à ${horloge(instant)}`;
export const luLe = (date: string): string => `Relevé le ${jour(`${date}T00:00`)} par Régie.`;
export const sansZones = (noms: string): string => `Régie ne sait pas où sont les boutons sur ${noms} : elle n'y dessine rien.`;
export const AUCUNE_IMAGE = 'Aucune image à montrer pour ce fichier. Pose les zones sur la vidéo pour regarder.';
export const POSER = 'Voir sur la vidéo';
export const enleverZones = (nom: string): string => `Enlever les zones de ${nom}`;
export const RIEN_DE_CACHE = "Rien n'est caché";
export const QUELQUE_CHOSE = 'Quelque chose est caché';
export const PHRASE_REGLAGES = 'Les réseaux posent leurs boutons et leurs textes sur ta vidéo. Régie connaît leur place et te montre ce qu\'ils cachent, dans le contrôle de chaque vidéo.';
export const NOTE_REGLAGES = 'Les réseaux déplacent leurs boutons de temps en temps. En cas de doute, regarde ta vidéo dans leur appli.';
