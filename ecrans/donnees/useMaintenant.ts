// L'heure qu'il est, à la minute : l'appli reste ouverte des jours entiers, et une heure prévue finit par passer.
import { useSyncExternalStore } from 'react';

export const MINUTE_MS = 60_000;

const suivre = (relire: () => void) => {
	let minuteur: ReturnType<typeof setTimeout>;
	const attendre = () => { minuteur = setTimeout(() => { relire(); attendre(); }, MINUTE_MS - (Date.now() % MINUTE_MS)); };
	attendre();
	// Un ordinateur en veille n'a pas compté les minutes.
	addEventListener('focus', relire);
	return () => { clearTimeout(minuteur); removeEventListener('focus', relire); };
};

export const useMaintenant = (): number => useSyncExternalStore(suivre, () => Math.floor(Date.now() / MINUTE_MS) * MINUTE_MS);
