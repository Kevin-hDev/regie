import { useSyncExternalStore } from 'react';
import type { Lecteur } from './useLecteur.ts';

/** L'instant du lecteur, arrondi au pas voulu : l'écran ne se redessine que quand ce pas change. */
export const useInstant = (lecteur: Lecteur, pas: number): number => useSyncExternalStore(lecteur.suivre, () => Math.floor(lecteur.instant() / pas + 1e-6) * pas);
