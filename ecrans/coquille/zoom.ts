// Le zoom de l'appli installée : il pose --zoom à la racine, le thème fait le reste.
import { useSyncExternalStore } from 'react';
import { lirePreference, noterPreference } from '../donnees/preferences.ts';

const PALIERS = [75, 80, 90, 100, 110, 125, 150, 175, 200];
/** Sous cette largeur, comptée à 100 %, les volets ne tiennent plus : un palier qui n'en laisse pas autant n'est pas posé. */
const LARGEUR_UTILE = 640;
const CHANGE = 'regie-zoom';
export type Sens = -1 | 0 | 1;

const permis = () => PALIERS.filter((palier) => palier <= 100 || innerWidth >= LARGEUR_UTILE * palier / 100);

/** Le palier gardé, ou le plus grand que la fenêtre permet : il revient quand elle s'élargit. */
function lire(): number {
	const garde = lirePreference('zoom');
	return Math.min(typeof garde === 'number' && PALIERS.includes(garde) ? garde : 100, permis().at(-1)!);
}

export function appliquerZoom(palier = lire()): void {
	if (palier / 100 === zoomPose()) return;
	document.documentElement.style.setProperty('--zoom', String(palier / 100));
	dispatchEvent(new Event(CHANGE));
}

/** Passe au palier voisin, ou revient à 100 avec 0. Rend le palier posé. */
export function changerZoom(sens: Sens): number {
	const paliers = permis();
	const palier = sens === 0 ? 100 : paliers[Math.max(0, Math.min(paliers.length - 1, paliers.indexOf(lire()) + sens))];
	noterPreference('zoom', palier);
	appliquerZoom(palier);
	return palier;
}

/** Le clavier français donne « à » sur la touche du 0 : la touche physique compte aussi. */
export function sensDuZoom({ key, code, metaKey, ctrlKey, altKey }: Pick<KeyboardEvent, 'key' | 'code' | 'metaKey' | 'ctrlKey' | 'altKey'>): Sens | null {
	if (!(metaKey || ctrlKey) || altKey) return null;
	if (key === '+' || key === '=') return 1;
	if (key === '-') return -1;
	return key === '0' || code === 'Digit0' || code === 'Numpad0' ? 0 : null;
}

/** Le facteur en cours, pour ce qui se dessine en pixels dans le code. */
export const zoomPose = (): number => Number(document.documentElement.style.getPropertyValue('--zoom')) || 1;
const suivre = (quand: () => void) => { addEventListener(CHANGE, quand); return () => removeEventListener(CHANGE, quand); };
export const useZoom = (): number => useSyncExternalStore(suivre, zoomPose);
const suivreFenetre = (quand: () => void) => { addEventListener('resize', quand); return () => removeEventListener('resize', quand); };
/** Le plus petit et le plus grand palier que cette fenêtre permet. */
export const useBornesZoom = (): [number, number] => [PALIERS[0], useSyncExternalStore(suivreFenetre, () => permis().at(-1)!)];
