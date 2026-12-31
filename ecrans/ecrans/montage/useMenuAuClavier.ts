// Maj F10 ouvre le menu de ce qui a le clavier, comme un clic droit : sur un Mac, aucune touche ne le fait. La touche Menu d'un
// clavier Windows l'ouvre déjà toute seule.
import { useEffect } from 'react';

export function useMenuAuClavier(): void {
	useEffect(() => {
		const surTouche = (evenement: KeyboardEvent) => {
			const { key, shiftKey, target } = evenement;
			if (key !== 'F10' || !shiftKey || evenement.defaultPrevented || !(target instanceof Element)) return;
			evenement.preventDefault();
			const { left, bottom } = target.getBoundingClientRect();
			target.dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: Math.max(0, left), clientY: bottom }));
		};
		addEventListener('keydown', surTouche);
		return () => removeEventListener('keydown', surTouche);
	}, []);
}
