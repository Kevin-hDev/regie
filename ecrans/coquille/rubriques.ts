// Les rubriques de la barre latérale. Une fonction qui n'est pas encore là n'a pas de rubrique.
import { AudioLines, CalendarDays, ChartNoAxesColumn, CircleCheck, Clapperboard, Clock, Film, HardDrive, House, Image, Inbox, Lightbulb, type LucideIcon, MessageSquare, Mic, PackageCheck, Scissors, Send, Settings, ShieldAlert, Volume2, Wrench } from 'lucide-react';
import type { Comptes } from '../donnees/comptes.ts';
import { estADater, estPrete, estSortie } from '../donnees/etapes.ts';
import type { ListeEtapes } from '../plateforme/contrat/ListeEtapes.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { GROUPES, TITRES } from '../textes/ecrans.ts';
import { idVideo } from './route.ts';

export type Rubrique = { chemin: string; nom: string; icone: LucideIcon; compte?: keyof Comptes; /** Cachée tant que son compte est nul. */ siBesoin?: boolean };
export const ACCUEIL: Rubrique = { chemin: 'accueil', nom: TITRES.accueil, icone: House };
export const REGLAGES: Rubrique = { chemin: 'reglages', nom: TITRES.reglages, icone: Settings };
export const FAMILLES: { nom: string; rubriques: Rubrique[] }[] = [
	{ nom: GROUPES.videos, rubriques: [
		{ chemin: 'videos/a-trier', nom: TITRES.aTrier, icone: Inbox, compte: 'aTrier', siBesoin: true },
		{ chemin: 'videos/montages', nom: TITRES.montages, icone: Scissors, compte: 'montages' },
		{ chemin: 'videos/finir', nom: TITRES.finir, icone: Clapperboard, compte: 'aFinir' },
		{ chemin: 'videos/pretes', nom: TITRES.pretes, icone: PackageCheck, compte: 'pretes' },
		{ chemin: 'videos/toutes', nom: TITRES.toutes, icone: Film },
		{ chemin: 'videos/programmees', nom: TITRES.programmees, icone: Clock, compte: 'programmees' },
		{ chemin: 'videos/publiees', nom: TITRES.publiees, icone: CircleCheck },
	] },
	{ nom: GROUPES.suivi, rubriques: [
		{ chemin: 'calendrier', nom: TITRES.calendrier, icone: CalendarDays },
		{ chemin: 'chiffres', nom: TITRES.chiffres, icone: ChartNoAxesColumn },
		{ chemin: 'retours', nom: TITRES.retours, icone: MessageSquare, compte: 'retours' },
		{ chemin: 'automations', nom: TITRES.automations, icone: Send },
	] },
	{ nom: GROUPES.atelier, rubriques: [
		{ chemin: 'idees', nom: TITRES.idees, icone: Lightbulb },
		{ chemin: 'musiques', nom: TITRES.musiques, icone: AudioLines },
		{ chemin: 'bruitages', nom: TITRES.bruitages, icone: Volume2 },
		{ chemin: 'voix', nom: TITRES.voix, icone: Mic },
		{ chemin: 'images', nom: TITRES.images, icone: Image },
	] },
	{ nom: GROUPES.outils, rubriques: [
		{ chemin: 'outils', nom: TITRES.outils, icone: Wrench },
		{ chemin: 'menage', nom: TITRES.menage, icone: HardDrive },
		{ chemin: 'erreurs', nom: TITRES.erreurs, icone: ShieldAlert },
	] },
];

const PAR_ETAPE = { a_trier: 'videos/a-trier', en_cours: 'videos/finir', publiee: 'videos/publiees', abandonnee: 'videos/toutes' };
/** La rubrique à allumer : l'écran lui-même, ou celle où se trouve la vidéo ouverte. Aucune tant que la liste n'est pas lue. */
export function rubriqueDe(chemin: string, videos: VideoVue[] | undefined, listes: ListeEtapes[]): string | null {
	if (chemin.startsWith(`${REGLAGES.chemin}/`)) return REGLAGES.chemin;
	if (chemin.startsWith('montage/')) return 'videos/montages';
	if (!chemin.startsWith('video/')) return chemin;
	const video = videos?.find(({ id }) => id === idVideo(chemin));
	if (video === undefined) return null;
	if (estSortie(video, listes)) return 'videos/publiees';
	if (estPrete(video, listes)) return estADater(video, listes) ? 'videos/pretes' : 'videos/programmees';
	return PAR_ETAPE[video.etape.type];
}
