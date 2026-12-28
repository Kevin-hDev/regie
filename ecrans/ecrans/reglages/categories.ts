// Les catégories des réglages, dans l'ordre où elles se lisent : seule liste, d'où viennent la colonne, le menu et les adresses.
import { AppWindow, Clapperboard, Cog, Folder, History, type LucideIcon, Plug, Sparkles, Users } from 'lucide-react';
import { lien } from '../../coquille/route.ts';
import * as T from '../../textes/categoriesReglages.ts';

export const CATEGORIES = {
	general: { nom: T.GENERAL, icone: Cog },
	apparence: { nom: T.APPARENCE, icone: AppWindow },
	dossiers: { nom: T.DOSSIERS, icone: Folder },
	comptes: { nom: T.COMPTES, icone: Users },
	videos: { nom: T.VIDEOS, icone: Clapperboard },
	connexions: { nom: T.CONNEXIONS, icone: Plug },
	ia: { nom: T.IA, icone: Sparkles },
	version: { nom: T.HISTORIQUE_ET_VERSION, icone: History },
} satisfies Record<string, { nom: string; icone: LucideIcon }>;
export type Categorie = keyof typeof CATEGORIES;
export const LISTE = Object.keys(CATEGORIES) as Categorie[];

/** « comptes » dans « reglages/comptes ». Une adresse d'avant, ou mal écrite, mène à la première. */
export const categorieDe = (chemin: string): Categorie => LISTE.find((une) => chemin === `reglages/${une}`) ?? 'general';
export const lienReglages = (categorie: Categorie): string => lien(`reglages/${categorie}`);
