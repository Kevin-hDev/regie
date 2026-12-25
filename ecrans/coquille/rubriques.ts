import { AudioLines, CalendarDays, ChartColumn, CircleCheck, Clapperboard, Clock3, Film, House, MessageSquare, Settings, Shapes, type LucideIcon } from 'lucide-react';

export type Rubrique = { chemin: string; nom: string; icone: LucideIcon };
export const ACCUEIL: Rubrique = { chemin: 'accueil', nom: 'Accueil', icone: House };
export const REGLAGES: Rubrique = { chemin: 'reglages', nom: 'Réglages', icone: Settings };
export const FAMILLES: { nom: string; rubriques: Rubrique[] }[] = [
	{ nom: 'Vidéos', rubriques: [
		{ chemin: 'videos/finir', nom: 'À finir', icone: Clapperboard },
		{ chemin: 'videos/toutes', nom: 'Toutes', icone: Film },
		{ chemin: 'videos/programmees', nom: 'Programmées', icone: Clock3 },
		{ chemin: 'videos/en-ligne', nom: 'En ligne', icone: CircleCheck },
	] },
	{ nom: 'Suivi', rubriques: [
		{ chemin: 'calendrier', nom: 'Calendrier', icone: CalendarDays },
		{ chemin: 'chiffres', nom: 'Chiffres', icone: ChartColumn },
		{ chemin: 'videos/retours', nom: 'Retours', icone: MessageSquare },
	] },
	{ nom: 'Atelier', rubriques: [
		{ chemin: 'catalogue', nom: 'Catalogue', icone: Shapes },
		{ chemin: 'musiques', nom: 'Musiques', icone: AudioLines },
	] },
];
export const TOUTES = [ACCUEIL, ...FAMILLES.flatMap(({ rubriques }) => rubriques), REGLAGES];
