import { useCallback, useEffect, useRef, useState } from 'react';
import { noterParametres } from '../../coquille/route.ts';

/** WebKit refuse plus de 100 écritures d'adresse en 30 secondes : une flèche maintenue en ferait 900. */
const ECART_MS = 400;

/**
 * L'élément choisi, tout de suite à l'écran, puis noté dans l'adresse. `pose` : l'adresse l'a rejoint. Tant qu'il
 * file d'un élément à l'autre, la fiche ne se demande pas.
 */
export function useChoix(adresse: string | null): { choisi: string | null; pose: boolean; choisir: (id: string) => void } {
	const [{ choisi, lue }, setEtat] = useState({ choisi: adresse, lue: adresse });
	// L'adresse a changé : notre écriture, un retour arrière, un lien, un élément ajouté.
	if (lue !== adresse) setEtat({ choisi: adresse, lue: adresse });
	const dernier = useRef(-ECART_MS);
	const minuteur = useRef(0);
	const choisir = useCallback((id: string) => {
		setEtat((avant) => ({ ...avant, choisi: id }));
		clearTimeout(minuteur.current);
		const noter = () => { dernier.current = performance.now(); noterParametres({ element: id }); };
		const attente = dernier.current + ECART_MS - performance.now();
		if (attente <= 0) noter();
		else minuteur.current = window.setTimeout(noter, attente);
	}, []);
	// Partie de l'écran, une écriture en retard irait à l'écran suivant.
	useEffect(() => () => clearTimeout(minuteur.current), []);
	return { choisi, pose: choisi === adresse, choisir };
}
