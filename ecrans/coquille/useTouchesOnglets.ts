// Les onglets au clavier, et un lien ouvert à côté : ⌘ clic ou clic du milieu.
import { useEffect } from 'react';
import { SUR_MAC } from '../plateforme/surMac.ts';
import { useOnglets, voisin } from './onglets.ts';
import { useGestesOnglets } from './useGestesOnglets.ts';

const commande = ({ metaKey, ctrlKey }: MouseEvent | KeyboardEvent) => (SUR_MAC ? metaKey && !ctrlKey : ctrlKey && !metaKey);

export function useTouchesOnglets(): void {
	const { choisi } = useOnglets();
	const { ouvrir, fermer } = useGestesOnglets();
	useEffect(() => {
		// Dans un champ aussi : aucune de ces touches n'écrit.
		const surTouche = (evenement: KeyboardEvent) => {
			const { key, ctrlKey, metaKey, altKey, shiftKey, repeat } = evenement;
			if (evenement.defaultPrevented || altKey || document.querySelector('dialog[open]') !== null) return;
			const versVoisin = key === 'Tab' && ctrlKey && !metaKey ? () => voisin(shiftKey ? -1 : 1) : undefined;
			const faire = versVoisin ?? (commande(evenement) && !shiftKey ? { t: () => ouvrir(), w: fermer && (() => fermer(choisi)) }[key.toLowerCase()] : undefined);
			// Tenue, la touche qui vient de fermer l'avant-dernier onglet irait au menu du Mac, qui ferme la fenêtre.
			if (!faire && !(repeat && commande(evenement) && key.toLowerCase() === 'w')) return;
			evenement.preventDefault();
			// Une touche tenue viderait la fenêtre, ou la remplirait.
			if (repeat || !faire) return;
			// Un champ s'enregistre quand on le quitte : l'écran part avant, et la frappe avec lui.
			(document.activeElement as HTMLElement | null)?.blur();
			faire();
		};
		const surClic = (evenement: MouseEvent) => {
			if (evenement.defaultPrevented || !(evenement.button === 1 || (evenement.button === 0 && commande(evenement)))) return;
			const adresse = (evenement.target as Element).closest('a')?.getAttribute('href');
			if (!adresse?.startsWith('#/')) return;
			evenement.preventDefault();
			ouvrir(adresse, { choisir: false });
		};
		addEventListener('keydown', surTouche);
		addEventListener('click', surClic);
		addEventListener('auxclick', surClic);
		return () => { removeEventListener('keydown', surTouche); removeEventListener('click', surClic); removeEventListener('auxclick', surClic); };
	}, [choisi, ouvrir, fermer]);
}
