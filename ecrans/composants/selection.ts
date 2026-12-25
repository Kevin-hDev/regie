// Le choix de plusieurs éléments, comme dans le Finder : clic, Cmd ou Ctrl + clic, Maj + clic.
export type Touches = { ajouter: boolean; etendre: boolean };

/** ancre : d'où part une suite choisie avec Maj. Rend le nouveau choix et la nouvelle ancre. */
export function choisirDans(ordre: string[], avant: ReadonlySet<string>, ancre: string | null, cle: string, { ajouter, etendre }: Touches): { choix: Set<string>; ancre: string } {
	const depart = ancre === null ? -1 : ordre.indexOf(ancre);
	if (etendre && depart >= 0) {
		const arrivee = ordre.indexOf(cle);
		const suite = ordre.slice(Math.min(depart, arrivee), Math.max(depart, arrivee) + 1);
		return { choix: new Set(ajouter ? [...avant, ...suite] : suite), ancre: ancre! };
	}
	if (ajouter) {
		const choix = new Set(avant);
		if (!choix.delete(cle)) choix.add(cle);
		return { choix, ancre: cle };
	}
	return { choix: new Set([cle]), ancre: cle };
}
