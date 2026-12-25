// Les lignes en vue d'une longue liste qui défile avec le volet, sous d'autres choses : une seule zone défile.
import { defaultRangeExtractor, useVirtualizer } from '@tanstack/react-virtual';
import { useCallback, useLayoutEffect, useState, type RefObject } from 'react';

/** Le volet, ou l'écran entier quand la fenêtre est étroite. */
function defilantDe(liste: HTMLElement | null): HTMLElement | null {
	let parent = liste?.parentElement ?? null;
	while (parent !== null && !/auto|scroll/.test(getComputedStyle(parent).overflowY)) parent = parent.parentElement;
	return parent;
}

/** La hauteur d'une ligne vient de la feuille de style, dans `row-gap`. enVue : la ligne qui a le clavier reste dans la page. */
export function useLignes(zone: RefObject<HTMLElement | null>, combien: number, enVue: number | null) {
	const [{ haut, marge }, setMesure] = useState({ haut: 40, marge: 0 });
	useLayoutEffect(() => {
		const liste = zone.current;
		const defilant = defilantDe(liste);
		if (liste === null || defilant === null) return;
		const mesuree = { haut: parseFloat(getComputedStyle(liste).rowGap), marge: Math.round(liste.getBoundingClientRect().top - defilant.getBoundingClientRect().top + defilant.scrollTop) };
		if (mesuree.haut !== haut || mesuree.marge !== marge) setMesure(mesuree);
	});
	const lignes = useVirtualizer({
		count: combien, overscan: 10, estimateSize: () => haut, scrollMargin: marge, getScrollElement: useCallback(() => defilantDe(zone.current), [zone]),
		rangeExtractor: (plage) => [...new Set([...defaultRangeExtractor(plage), ...(enVue !== null && enVue < plage.count ? [enVue] : [])])].sort((a, b) => a - b),
	});
	useLayoutEffect(() => { lignes.measure(); }, [haut, lignes]);
	return { total: lignes.getTotalSize(), lignes: lignes.getVirtualItems().map(({ index, start }) => ({ rang: index, haut: start - marge })) };
}
