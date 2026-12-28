// Ce qui part vers le moteur pour une vidéo : une chose à la fois, dans l'ordre des gestes. Hors des écrans : quitter la
// vidéo n'abandonne rien, et ⌘Z attend que le geste d'avant soit enregistré pour défaire le bon.
import type { Id } from '../plateforme/contrat/Id.ts';

const files = new Map<Id, Promise<unknown>>();

/** video null : aucune en particulier, ça part tout de suite. Les comptes, écrits d'un bloc, ont aussi leur file (`useComptes`). */
export function aSonTour<T>(video: Id | null, faire: () => Promise<T>): Promise<T> {
	if (video === null) return faire();
	const tour = (files.get(video) ?? Promise.resolve()).then(faire);
	const fini = tour.catch(() => undefined).then(() => { if (files.get(video) === fini) files.delete(video); });
	files.set(video, fini);
	return tour;
}

/** Un geste attend encore la réponse du moteur. */
export const enAttente = (): boolean => files.size > 0;
