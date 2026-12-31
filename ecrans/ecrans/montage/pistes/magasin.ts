// Ce que les toiles dessinent et qui s'ouvre une seule fois : les bandes d'images des vidéos, les niveaux des sons.
export type Magasin<T> = { /** null : pas encore là, ou illisible. */ lire: (adresse: string) => T | null; suivre: (quand: () => void) => () => void; fermer: () => void };

/** Au-delà de `max`, le plus ancien demandé s'en va. */
export function magasin<T>(ouvrir: (adresse: string, arret: AbortSignal) => Promise<T>, max: number): Magasin<T> {
	const gardes = new Map<string, T | null>();
	const abonnes = new Set<() => void>();
	const arret = new AbortController();
	const charger = async (adresse: string) => {
		try {
			const lu = await ouvrir(adresse, arret.signal);
			if (arret.signal.aborted || !gardes.has(adresse)) return;
			gardes.set(adresse, lu);
			for (const quand of abonnes) quand();
		} catch (cause) {
			// Il reste noté illisible : sans quoi chaque dessin le redemanderait.
			if (!arret.signal.aborted) console.warn('Image ou niveaux illisibles', { adresse, cause });
		}
	};
	return {
		lire: (adresse) => {
			const garde = gardes.get(adresse);
			if (garde !== undefined) return garde;
			if (arret.signal.aborted) return null;
			if (gardes.size >= max) gardes.delete(gardes.keys().next().value!);
			gardes.set(adresse, null);
			void charger(adresse);
			return null;
		},
		suivre: (quand) => { abonnes.add(quand); return () => abonnes.delete(quand); },
		fermer: () => { arret.abort(); gardes.clear(); },
	};
}
