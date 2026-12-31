// Les bruitages fournis avec Régie, dans le volet Sons du montage.
import { dit } from '../langue/dire.ts';

export const FOURNIS = dit('Fournis par Régie');
export const CATEGORIE = dit('Catégorie');
export const TOUTES_CATEGORIES = dit('Toutes les catégories');
export const AUCUN_ICI = dit('Aucun bruitage de ce nom dans cette catégorie.');
export const categorie = (nom: string, nombre: number): string => `${nom} (${nombre})`;
