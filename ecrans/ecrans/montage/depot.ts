// Le montage ouvert prend ce qu'on lâche sur la fenêtre. `videos/Depot.tsx` reste le seul qui décide, et lui passe la main.
let oreille: ((lieux: string[]) => void) | null = null;

export function recevoirDepot(quand: (lieux: string[]) => void): () => void {
	oreille = quand;
	return () => { if (oreille === quand) oreille = null; };
}

/** Faux quand aucun montage n'est ouvert. */
export function pourLeMontage(lieux: string[]): boolean {
	oreille?.(lieux);
	return oreille !== null;
}
