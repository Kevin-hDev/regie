import { useMemo, useRef } from 'react';
import type { ElementVu } from '../../plateforme/contrat/ElementVu.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import { filtrer, type Filtres } from './filtres.ts';

/**
 * Ce que la liste montre, et l'élément dont la fiche est ouverte. Noter la licence d'un élément « À régler » le fait
 * sortir du filtre : il y reste tant que les réglages ne changent pas, sinon sa fiche partirait au milieu du travail.
 */
export function useVisibles(tous: ElementVu[], rayon: Rayon, filtres: Filtres, voulu: string | null): { visibles: ElementVu[]; vu: ElementVu | undefined } {
	const avant = useRef<{ filtres: Filtres; montre: string | null }>({ filtres, montre: null });
	const visibles = useMemo(() => filtrer(tous, rayon, filtres, avant.current.filtres === filtres ? avant.current.montre : null), [tous, rayon, filtres]);
	const vu = visibles.find(({ id }) => id === voulu) ?? visibles[0];
	avant.current = { filtres, montre: vu?.id ?? null };
	return { visibles, vu };
}
