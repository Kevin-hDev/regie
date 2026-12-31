// Ce qu'un onglet dit de sa page : son icône, le titre de la vidéo ou le nom de la rubrique, et son dossier.
import { Film, Search, type LucideIcon } from 'lucide-react';
import type { AtelierVu } from '../plateforme/contrat/AtelierVu.ts';
import type { VideoVue } from '../plateforme/contrat/VideoVue.ts';
import { nomDeDossier } from '../textes/coquille.ts';
import { TITRES } from '../textes/ecrans.ts';
import { VIDEO_INTROUVABLE } from '../textes/onglets.ts';
import type { Onglet } from './listeOnglets.ts';
import { idVideo, lireRoute, surUneVideo } from './route.ts';
import { ACCUEIL, FAMILLES, REGLAGES, rubriqueDe, type Rubrique } from './rubriques.ts';

type Page = Pick<Rubrique, 'nom' | 'icone'>;
const RUBRIQUES = new Map([ACCUEIL, REGLAGES, ...FAMILLES.flatMap(({ rubriques }) => rubriques)].map((une) => [une.chemin, une]));
const RECHERCHE: Page = { nom: TITRES.recherche, icone: Search };

function pageDe(chemin: string, videos: VideoVue[] | undefined, atelier: AtelierVu | null | undefined): Page {
	const rubrique = RUBRIQUES.get(rubriqueDe(chemin, videos, atelier?.fiche.listes ?? []) ?? '');
	if (chemin === 'recherche') return RECHERCHE;
	// Toute adresse inconnue mène à l'accueil.
	if (!surUneVideo(chemin)) return rubrique ?? ACCUEIL;
	const titre = videos === undefined ? TITRES.video : videos.find(({ id }) => id === idVideo(chemin))?.titre ?? VIDEO_INTROUVABLE;
	return { nom: titre, icone: rubrique?.icone ?? Film };
}

export function nommer({ adresse, dossier }: Pick<Onglet, 'adresse' | 'dossier'>, videos: VideoVue[] | undefined, atelier: AtelierVu | null | undefined): { nom: string; icone: LucideIcon; dossier: string | null } {
	// Comme le choix du dossier : un dossier de sons n'a pas de vidéos à montrer.
	const sources = (atelier?.sources ?? []).filter(({ usage }) => usage === 'videos');
	const source = sources.length > 1 ? sources.find(({ id }) => id === dossier) : undefined;
	return { ...pageDe(lireRoute(adresse).chemin, videos, atelier), dossier: source ? nomDeDossier(source, sources) : null };
}
