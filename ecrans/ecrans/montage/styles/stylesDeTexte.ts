// Les styles prêts du volet Textes. Leur liste est aussi celle de la porte des IA (`style_pret.rs`) ; leurs noms sont dans `textes/stylesPrets.ts`.
import type { Animation } from '../../../plateforme/contrat/Animation.ts';
import type { StyleTexte } from '../../../plateforme/contrat/StyleTexte.ts';
import liste from './stylesDeTexte.json' with { type: 'json' };

export type FamilleDeTextes = 'titres' | 'accroches' | 'etiquettes' | 'citations' | 'neon' | 'retro' | 'manuscrits' | 'chiffres';
/** `arrivee` : le mouvement qui va avec ce style, sinon aucun. */
export type StyleDeTexte = { cle: string; famille: FamilleDeTextes; style: StyleTexte; arrivee?: Animation };

export const STYLES_DE_TEXTE = liste as StyleDeTexte[];
