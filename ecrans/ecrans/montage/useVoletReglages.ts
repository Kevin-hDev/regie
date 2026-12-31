// Quand la place manque, les réglages prennent celle de ce qu'on ajoute : au choix d'un plan ou d'un son, ou à la demande.
import { useEffect, useLayoutEffect, useRef, useState } from 'react';
import type { Id } from '../../plateforme/contrat/Id.ts';

/** Une fenêtre de 900, barre latérale rangée. La barre ouverte compte : c'est la place qui reste au lecteur qui décide. */
const DEUX_VOLETS_PX = 888;
export type Volet = 'ajouts' | 'reglages';

/** `garde` : celui qui ne se cache pas pour le moment ; ce qu'on demande entre-temps attend. `devant` : celui des deux qu'on voit ; null quand il y a la place pour les deux. */
export function useVoletReglages(choisi: Id | null, garde: Volet | null) {
	const ecran = useRef<HTMLElement>(null);
	const [etroit, setEtroit] = useState(false);
	const [volet, mettreDevant] = useState<Volet>('ajouts');
	const devant = etroit ? garde ?? volet : null;
	useLayoutEffect(() => {
		const mesurer = () => setEtroit(ecran.current !== null && ecran.current.clientWidth < DEUX_VOLETS_PX);
		mesurer();
		const veille = new ResizeObserver(mesurer);
		veille.observe(ecran.current!);
		return () => veille.disconnect();
	}, []);
	useEffect(() => mettreDevant(choisi === null ? 'ajouts' : 'reglages'), [choisi]);
	// Celui qui se cache avait peut-être le clavier : il passe au nom de celui qui prend sa place.
	useEffect(() => {
		if (document.activeElement?.getClientRects().length === 0) ecran.current?.querySelector<HTMLElement>('.rail-ajouts [aria-current]')?.focus();
	}, [devant]);
	return { ecran, devant, mettreDevant };
}
