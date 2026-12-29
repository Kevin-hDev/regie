// Les styles prêts des sous-titres. Leur liste est aussi celle de la porte des IA (`style_pret.rs`) ; leurs noms sont dans `textes/stylesPrets.ts`.
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { SousTitres } from '../../../plateforme/contrat/SousTitres.ts';
import type { StyleSousTitres } from '../../../plateforme/contrat/StyleSousTitres.ts';
import liste from './stylesDeSousTitres.json' with { type: 'json' };

/** `hauteur` : seulement pour un style fait pour un autre endroit que le bas de l'image. */
export type StyleDeSousTitres = { cle: string; mot_par_mot: boolean; hauteur?: number; style: StyleSousTitres };

export const STYLES_DE_SOUS_TITRES = liste as StyleDeSousTitres[];

const rien = (valeur: unknown) => valeur === null || valeur === undefined || valeur === false;
/** Un effet absent et un effet éteint se valent : le moteur n'écrit pas ce qui est éteint. */
const pareils = (un: unknown, autre: unknown): boolean => {
	if (rien(un) || rien(autre)) return rien(un) && rien(autre);
	if (typeof un !== 'object' || typeof autre !== 'object') return un === autre;
	const [a, b] = [un, autre] as Record<string, unknown>[];
	return [...new Set([...Object.keys(a), ...Object.keys(b)])].every((cle) => pareils(a[cle], b[cle]));
};

/** Celui que portent les sous-titres, tant qu'aucun réglage ne l'a changé. */
export const styleEnCours = ({ style, mot_par_mot }: Pick<SousTitres, 'style' | 'mot_par_mot'>): string | undefined =>
	STYLES_DE_SOUS_TITRES.find((un) => un.mot_par_mot === mot_par_mot && pareils(un.style, style))?.cle;

const HAUTEUR_DE_DEPART = 0.18;
/** La hauteur choisie à la main reste. Celle qu'un autre style avait imposée ne lui survit pas. */
export function mettreLeStyle({ style, mot_par_mot, hauteur }: StyleDeSousTitres, avant: Pick<SousTitres, 'hauteur'>): ChangementMontage {
	const imposee = STYLES_DE_SOUS_TITRES.some((un) => un.hauteur === avant.hauteur);
	return { quoi: 'style_sous_titres', style, mot_par_mot, hauteur: hauteur ?? (imposee ? HAUTEUR_DE_DEPART : avant.hauteur) };
}
