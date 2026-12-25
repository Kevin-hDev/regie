// Seules les rangées en vue sont dans la page : 2 000 vidéos défilent comme 20.
import { defaultRangeExtractor, useVirtualizer } from '@tanstack/react-virtual';
import { useLayoutEffect, useState, type RefObject } from 'react';

type Mesure = { colonnes: number; haut: number };

/**
 * La feuille de style porte les mesures, ici seulement lues : `row-gap` est ce qu'une rangée prend en plus de son
 * image, `grid-auto-columns` la largeur la plus petite d'une affiche (grille).
 */
export function useRangees(zone: RefObject<HTMLUListElement | null>, { actif, grille, total, enVue }: { actif: boolean; grille: boolean; total: number; enVue: number }) {
	const [{ colonnes, haut }, setMesure] = useState<Mesure>({ colonnes: 1, haut: 44 });
	useLayoutEffect(() => {
		const liste = zone.current;
		if (!actif || liste === null) return;
		const mesurer = () => {
			const style = getComputedStyle(liste);
			const plus = parseFloat(style.rowGap);
			if (!grille) return setMesure({ colonnes: 1, haut: plus });
			const ecart = parseFloat(style.columnGap);
			const dedans = liste.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
			const nombre = Math.max(1, Math.floor((dedans + ecart) / (parseFloat(style.gridAutoColumns) + ecart)));
			const affiche = (dedans - ecart * (nombre - 1)) / nombre;
			setMesure({ colonnes: nombre, haut: Math.round((affiche * 16) / 9 + plus) });
		};
		mesurer();
		const veille = new ResizeObserver(mesurer);
		veille.observe(liste);
		return () => veille.disconnect();
	}, [zone, actif, grille]);
	const rangees = useVirtualizer({
		enabled: actif, count: total, lanes: colonnes, overscan: 8, estimateSize: () => haut, getScrollElement: () => zone.current,
		// L'élément qui a le clavier reste dans la page, même hors de vue.
		rangeExtractor: (plage) => [...new Set([...defaultRangeExtractor(plage), ...(enVue < plage.count ? [enVue] : [])])].sort((a, b) => a - b),
	});
	useLayoutEffect(() => { if (actif) rangees.measure(); }, [actif, haut, colonnes, rangees]);
	return { colonnes, haut, rangees };
}
