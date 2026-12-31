// Tirer un élément à la souris ou au doigt. La fenêtre de l'appli reçoit les fichiers déposés, ce qui coupe le
// glisser-déposer du navigateur : on suit le pointeur nous-mêmes.
import { useEffect, useRef, useState, type PointerEvent } from 'react';

/** En deçà, c'est un clic. */
const SEUIL = 5;

export type Tirage<Objet> = { objet: Objet; x: number; y: number; /** La cible du moment : ce que rend `cibleDe`. */ sur: string | null };

/** Par défaut, la valeur de `data-cible` sous le pointeur. */
const sous = (x: number, y: number): string | null => document.elementFromPoint(x, y)?.closest('[data-cible]')?.getAttribute('data-cible') ?? null;

export function useTirer<Objet>(deposer: (objet: Objet, cible: string) => void, cibleDe: (x: number, y: number, objet: Objet) => string | null = sous): { tirage: Tirage<Objet> | null; prendre: (evenement: PointerEvent, objet: Objet) => void } {
	const [tirage, setTirage] = useState<Tirage<Objet> | null>(null);
	const arreter = useRef(() => {});
	useEffect(() => () => arreter.current(), []);
	const prendre = (depart: PointerEvent, objet: Objet) => {
		// Au doigt, le même geste fait défiler.
		if (depart.button !== 0 || depart.pointerType === 'touch') return;
		arreter.current();
		const fin = new AbortController();
		const { signal } = fin;
		let parti = false;
		arreter.current = () => { fin.abort(); setTirage(null); };
		addEventListener('pointermove', ({ clientX: x, clientY: y }) => {
			parti ||= Math.hypot(x - depart.clientX, y - depart.clientY) > SEUIL;
			if (parti) setTirage({ objet, x, y, sur: cibleDe(x, y, objet) });
		}, { signal });
		addEventListener('pointerup', ({ clientX, clientY }) => {
			const cible = parti ? cibleDe(clientX, clientY, objet) : null;
			// Le clic qui suit un tirage ne doit rien choisir, ni suivre un lien.
			if (parti) {
				const avaler = (clic: Event) => { clic.stopPropagation(); clic.preventDefault(); };
				addEventListener('click', avaler, { capture: true, once: true });
				setTimeout(() => removeEventListener('click', avaler, { capture: true }));
			}
			arreter.current();
			if (cible !== null) deposer(objet, cible);
		}, { signal });
		addEventListener('pointercancel', () => arreter.current(), { signal });
		addEventListener('keydown', ({ key }) => { if (key === 'Escape') arreter.current(); }, { signal });
	};
	return { tirage, prendre };
}
