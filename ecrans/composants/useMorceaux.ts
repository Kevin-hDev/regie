// Affiche une longue liste par morceaux de soixante : la suite s'ajoute quand la fin approche de l'écran.
import { useCallback, useEffect, useRef, useState } from 'react';

const PAR_MORCEAU = 60;

export function useMorceaux(total: number, signature: string) {
	const [etat, setEtat] = useState({ signature, visibles: PAR_MORCEAU });
	const visibles = etat.signature === signature ? etat.visibles : PAR_MORCEAU;
	const observateur = useRef<IntersectionObserver | null>(null);
	const montrer = useCallback((jusqua: number) => setEtat((avant) => {
		const actuels = avant.signature === signature ? avant.visibles : PAR_MORCEAU;
		return { signature, visibles: Math.max(actuels, jusqua) };
	}), [signature]);
	// La marque de fin est remontée à chaque morceau (key), donc l'observateur se redéclenche tant qu'elle reste visible.
	const fin = useCallback((marque: HTMLElement | null) => {
		observateur.current?.disconnect();
		if (marque === null) return;
		observateur.current = new IntersectionObserver(([{ isIntersecting }]) => { if (isIntersecting) montrer(visibles + PAR_MORCEAU); }, { rootMargin: '600px' });
		observateur.current.observe(marque);
	}, [montrer, visibles]);
	useEffect(() => () => observateur.current?.disconnect(), []);
	return { visibles: Math.min(visibles, total), reste: visibles < total, fin, montrer };
}
