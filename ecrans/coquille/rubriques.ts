// Les rubriques de la barre latérale. Une fonction qui n'est pas encore là n'a pas de rubrique.
import { CircleCheck, Clapperboard, Film, House, Inbox, MessageSquare, Settings, type LucideIcon } from 'lucide-react';
import type { Comptes } from '../donnees/comptes.ts';
import { GROUPES, TITRES } from '../textes/ecrans.ts';

export type Rubrique = { chemin: string; nom: string; icone: LucideIcon; compte?: keyof Comptes; /** Cachée tant que son compte est nul. */ siBesoin?: boolean };
export const ACCUEIL: Rubrique = { chemin: 'accueil', nom: TITRES.accueil, icone: House };
export const REGLAGES: Rubrique = { chemin: 'reglages', nom: TITRES.reglages, icone: Settings };
export const FAMILLES: { nom: string; rubriques: Rubrique[] }[] = [
	{ nom: GROUPES.videos, rubriques: [
		{ chemin: 'videos/a-trier', nom: TITRES.aTrier, icone: Inbox, compte: 'aTrier', siBesoin: true },
		{ chemin: 'videos/finir', nom: TITRES.finir, icone: Clapperboard, compte: 'aFinir' },
		{ chemin: 'videos/toutes', nom: TITRES.toutes, icone: Film },
		{ chemin: 'videos/publiees', nom: TITRES.publiees, icone: CircleCheck },
	] },
	{ nom: GROUPES.suivi, rubriques: [
		{ chemin: 'retours', nom: TITRES.retours, icone: MessageSquare, compte: 'retours' },
	] },
];
