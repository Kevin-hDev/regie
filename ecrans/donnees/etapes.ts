// Où en est une vidéo. Une seule règle : elle est prête quand elle arrive à la dernière étape de sa liste.
import type { ListeEtapes } from '../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { estAClasser, estProgrammee } from './sorties.ts';

/** Retirée de « Montages », elle garde son montage : « Monter » ou un changement l'y remet. */
export const estDansMontages = ({ montage, hors_montages }: VideoVue): boolean => montage && !hors_montages;

export const estPrete = ({ etape }: VideoVue, listes: ListeEtapes[]): boolean =>
	etape.type === 'en_cours' && listes.find(({ id }) => id === etape.liste)?.etapes.at(-1)?.id === etape.etape;

export const estAFinir = (video: VideoVue, listes: ListeEtapes[]): boolean => video.etape.type === 'en_cours' && !estPrete(video, listes);
/** En ligne : rangée ainsi, ou prête et sortie partout où elle était prévue, même si personne ne l'a encore rangée. */
export const estSortie = (video: VideoVue, listes: ListeEtapes[]): boolean => video.etape.type === 'publiee' || (estPrete(video, listes) && estAClasser(video));
/** Prête et sans date : une fois datée, elle se suit dans « Programmées ». */
export const estADater = (video: VideoVue, listes: ListeEtapes[]): boolean => estPrete(video, listes) && !estProgrammee(video) && !estSortie(video, listes);
