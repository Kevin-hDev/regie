// Tirer ce qui est posé sur les pistes : le seuil avant de partir, et les pistes qui défilent sous la main.
import { useEffect, useRef, useState, type PointerEvent, type RefObject } from 'react';

// Un doigt posé glisse toujours un peu : en deçà, c'est un appui.
const SEUIL_BOUGE_PX = { souris: 3, doigt: 10 };
/** À cette distance d'un bord, les pistes défilent ; tout au bord, de `VITE_PX` par image. */
const BORD_PX = 36;
const VITE_PX = 18;

type Suites<T> = {
	/** `dx` : depuis l'appui, ce que les pistes ont défilé compris. Rend false quand ce qu'on tirait n'existe plus. */
	bouger: (objet: T, dx: number, y: number) => boolean;
	/** Le geste est fini, gardé ou non. Vient avant `lacher`. */ oublier: () => void;
	lacher: (objet: T) => void;
};
type Geste<T> = { objet: T; pointeur: number; seuilPx: number; x: number; y: number; defile: number; iciX: number; iciY: number; parti: boolean };

/** `cadre` : ce qui défile quand on tire près de son bord. Échap renonce au geste en cours. */
export function useGlisser<T>(zone: RefObject<HTMLElement | null>, suites: Suites<T>, cadre?: RefObject<HTMLElement | null>) {
	const geste = useRef<Geste<T> | null>(null);
	const [tire, setTire] = useState<T | null>(null);
	const defile = () => cadre?.current?.scrollLeft ?? 0;
	const oublier = () => { geste.current = null; setTire(null); suites.oublier(); };
	const suivre = (actuel: Geste<T>) => { if (!suites.bouger(actuel.objet, actuel.iciX - actuel.x + defile() - actuel.defile, actuel.iciY)) oublier(); };

	const suivreIci = useRef(suivre);
	suivreIci.current = suivre;
	useEffect(() => {
		if (tire === null || cadre === undefined) return;
		let image = 0;
		const defiler = () => {
			image = requestAnimationFrame(defiler);
			const [vue, actuel] = [cadre.current, geste.current];
			if (vue === null || actuel === null) return;
			const { left, right } = vue.getBoundingClientRect();
			const debut = vue.querySelector('.piste-nom')?.getBoundingClientRect().right ?? left;
			const dehors = Math.max(0, actuel.iciX - (right - BORD_PX)) - Math.max(0, debut + BORD_PX - actuel.iciX);
			const avant = vue.scrollLeft;
			if (dehors !== 0) vue.scrollLeft += Math.max(-1, Math.min(1, dehors / BORD_PX)) * VITE_PX;
			if (vue.scrollLeft !== avant) suivreIci.current(actuel);
		};
		image = requestAnimationFrame(defiler);
		return () => cancelAnimationFrame(image);
	}, [tire, cadre]);

	const oublierIci = useRef(oublier);
	oublierIci.current = oublier;
	useEffect(() => {
		if (tire === null) return;
		// Avant l'écran, pour qui Échap rend la liste.
		const surEchap = (evenement: KeyboardEvent) => { if (evenement.key === 'Escape') { evenement.preventDefault(); evenement.stopPropagation(); oublierIci.current(); } };
		addEventListener('keydown', surEchap, true);
		return () => removeEventListener('keydown', surEchap, true);
	}, [tire]);

	const prendre = ({ button, pointerId, pointerType, clientX: x, clientY: y }: PointerEvent, objet: T) => {
		if (button !== 0) return;
		geste.current = { objet, pointeur: pointerId, seuilPx: SEUIL_BOUGE_PX[pointerType === 'mouse' ? 'souris' : 'doigt'], x, y, defile: defile(), iciX: x, iciY: y, parti: false };
	};
	const surBouge = ({ pointerId, buttons, clientX, clientY }: PointerEvent) => {
		const actuel = geste.current;
		if (actuel === null || pointerId !== actuel.pointeur || zone.current === null) return;
		// Relâché hors de la fenêtre, personne ne l'a dit à la page.
		if (buttons === 0) return oublier();
		Object.assign(actuel, { iciX: clientX, iciY: clientY });
		if (!actuel.parti) {
			if (Math.hypot(clientX - actuel.x, clientY - actuel.y) < actuel.seuilPx) return;
			zone.current.setPointerCapture(pointerId);
			actuel.parti = true;
			setTire(actuel.objet);
		}
		suivre(actuel);
	};
	const surLache = () => {
		const actuel = geste.current;
		oublier();
		if (actuel?.parti) suites.lacher(actuel.objet);
	};
	return { /** null tant que rien n'a bougé. */ tire, prendre, ecouteurs: { onPointerMove: surBouge, onPointerUp: surLache, onPointerCancel: oublier } };
}
