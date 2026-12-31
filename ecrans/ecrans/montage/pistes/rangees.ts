// Les rangées des dessus se calculent : deux qui se chevauchent vont sur deux rangées, et celui de devant est au-dessus.
type Pose = { debutS: number; finS: number };

/** `dans` : l'ordre du dessin, le dernier devant. Rend les rangées, celle du haut d'abord. */
export function rangees<T extends Pose>(dans: T[]): T[][] {
	const faites: T[][] = [];
	for (const un of dans) {
		let rang = faites.length - 1;
		while (rang >= 0 && !faites[rang].some((autre) => autre.debutS < un.finS && un.debutS < autre.finS)) rang -= 1;
		(faites[rang + 1] ??= []).push(un);
	}
	return faites.reverse();
}
