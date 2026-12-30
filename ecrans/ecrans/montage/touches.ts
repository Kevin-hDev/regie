// Ce que chaque touche demande dans un montage. On lit la lettre écrite, pas la place de la touche : en azerty, W reste W.
import { sensDuZoom, type Sens } from '../../coquille/zoom.ts';
import { commandeTenue } from '../../plateforme/surMac.ts';

export type Demande =
	| { quoi: 'image'; images: number }
	| { quoi: 'deplacer'; images: number; pistes: number }
	| { quoi: 'zoom'; sens: Sens }
	| { quoi: 'couper' | 'couperPartout' | 'enleverAvant' | 'enleverApres' | 'supprimer' | 'dupliquer' | 'copier' | 'emporter' | 'coller' | 'toutChoisir' | 'aimant' | 'voirTout' | 'laisser' | 'exporter' };
type Seule = Exclude<Demande['quoi'], 'image' | 'deplacer' | 'zoom'>;
type Touche = Pick<KeyboardEvent, 'key' | 'code' | 'metaKey' | 'ctrlKey' | 'altKey' | 'shiftKey'>;

const PAS_LONG = 5;
const FLECHES: Record<string, [images: number, pistes: number]> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
const SEULES: Record<string, Seule> = { q: 'enleverAvant', w: 'enleverApres', p: 'aimant', Delete: 'supprimer', Backspace: 'supprimer', Escape: 'laisser' };
const AVEC_COMMANDE: Record<string, Seule> = { d: 'dupliquer', e: 'exporter', a: 'toutChoisir', c: 'copier', x: 'emporter', v: 'coller' };

export function demandeDe(touche: Touche, surMac?: boolean): Demande | null {
	const { key, metaKey, ctrlKey, altKey, shiftKey } = touche;
	const lettre = key.length === 1 ? key.toLowerCase() : key;
	const sens = sensDuZoom(touche);
	if (sens !== null) return { quoi: 'zoom', sens };
	if (metaKey || ctrlKey) {
		if (altKey || !commandeTenue(touche, surMac)) return null;
		if (lettre === 'b') return { quoi: shiftKey ? 'couperPartout' : 'couper' };
		return shiftKey || AVEC_COMMANDE[lettre] === undefined ? null : { quoi: AVEC_COMMANDE[lettre] };
	}
	const fleche = FLECHES[key];
	if (fleche !== undefined) {
		const [images, pistes] = fleche;
		const pas = images * (shiftKey ? PAS_LONG : 1);
		if (altKey) return { quoi: 'deplacer', images: pas, pistes };
		return images === 0 ? null : { quoi: 'image', images: pas };
	}
	if (altKey) return null;
	if (shiftKey) return lettre === 'z' ? { quoi: 'voirTout' } : null;
	return SEULES[lettre] === undefined ? null : { quoi: SEULES[lettre] };
}
