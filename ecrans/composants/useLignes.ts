// Les lignes en vue d'une longue liste qui défile avec le volet, sous d'autres choses : une seule zone défile.
import { defaultRangeExtractor, useVirtualizer } from '@tanstack/react-virtual';
import { useCallback, useLayoutEffect, useState, type RefObject } from 'react';

/** Le volet, ou l'écran entier quand la fenêtre est étroite. */
function defilantDe(liste: HTMLElement | null): HTMLElement | null {
	let parent = liste?.parentElement ?? null;
	while (parent !== null && !/auto|scroll/.test(getComputedStyle(parent).overflowY)) parent = parent.parentElement;
	return parent;
}

/** La hauteur d'une ligne vient de la feuille de style, dans `row-gap`. gardee : la ligne qui a le clavier reste dans la page.
    cleDe : les lignes n'ont pas toutes la même hauteur ; chacune se mesure (`mesurer`, avec `data-index`) et garde sa mesure sous sa clé. */
export function useLignes(zone: RefObject<HTMLElement | null>, combien: number, gardee: number | null, cleDe?: (rang: number) => string) {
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
		rangeExtractor: (plage) => [...new Set([...defaultRangeExtractor(plage), ...(gardee !== null && gardee < plage.count ? [gardee] : [])])].sort((a, b) => a - b),
		...(cleDe && { getItemKey: cleDe }),
	});
	useLayoutEffect(() => { lignes.measure({ keepMeasured: cleDe !== undefined }); }, [haut, lignes]);
	const enVue = (rang: number, enPartie = false): boolean => {
		const haute = lignes.scrollOffset ?? 0;
		const basse = haute + (lignes.scrollRect?.height ?? 0);
		return lignes.getVirtualItems().some(({ index, start, end }) => index === rang && (enPartie ? end > haute && start < basse : start >= haute && end <= basse));
	};
	return {
		total: lignes.getTotalSize(), lignes: lignes.getVirtualItems().map(({ index, start }) => ({ rang: index, haut: start - marge })), mesurer: lignes.measureElement,
		/** À l'écran, entière ou en partie. */ enVue, voir: (rang: number) => lignes.scrollToIndex(rang, { align: 'center' }),
	};
}
