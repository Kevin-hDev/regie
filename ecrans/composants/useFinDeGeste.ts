// Un réglage continu se montre pendant qu'il bouge, et ne part qu'une fois lâché : à la souris, au doigt ou au clavier.
import { useEffect, useRef } from 'react';

/** `finir` est aussi appelé quand rien n'est tenu : à lui de le savoir. */
export function useFinDeGeste(finir: () => void): void {
	const dernier = useRef(finir);
	dernier.current = finir;
	useEffect(() => {
		// Une touche tenue change un réglage dix fois : c'est un seul geste, fini quand elle remonte.
		let tenue = false;
		const appui = () => { tenue = true; };
		const souris = () => { tenue = false; };
		const change = () => { if (!tenue) dernier.current(); };
		const lache = () => { tenue = false; dernier.current(); };
		addEventListener('keydown', appui, true);
		addEventListener('pointerdown', souris, true);
		addEventListener('change', change);
		addEventListener('keyup', lache, true);
		addEventListener('blur', lache);
		return () => {
			removeEventListener('keydown', appui, true);
			removeEventListener('pointerdown', souris, true);
			removeEventListener('change', change);
			removeEventListener('keyup', lache, true);
			removeEventListener('blur', lache);
			dernier.current();
		};
	}, []);
}
