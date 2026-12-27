import { dit } from '../langue/dire.ts';
import type { LangueAppli } from '../plateforme/contrat/LangueAppli.ts';

export const TITRE = dit('Langue');
export const PHRASE = dit('La langue de Régie. Tes textes, eux, restent comme tu les as écrits.');
/** Chacune dans sa langue : c'est ainsi qu'on la retrouve quand l'appli en parle une autre. */
export const LANGUES: [langue: LangueAppli, nom: string][] = [['fr', 'Français'], ['en', 'English'], ['es', 'Español'], ['it', 'Italiano'], ['ru', 'Русский'], ['zh-Hant', '繁體中文']];
