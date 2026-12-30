// Tirer ce qui est posé sur les pistes : le seuil avant de partir, et les pistes qui défilent sous la main.
import { useEffect, useRef, useState, type PointerEvent, type RefObject } from 'react';

// Un doigt posé glisse toujours un peu : en deçà, c'est un appui.
const SEUIL_BOUGE_PX = { souris: 3, doigt: 10 };
/** À cette distance d'un bord, les pistes défilent ; tout au bord, de `VITE_PX` par image. */
const BORD_PX = 36;
const VITE_PX = 18;
/** Les pistes sont bien moins hautes que longues. */
const VITE_EN_HAUTEUR_PX = 6;
const defilement = (ici: number, debut: number, fin: number, vite: number) => Math.max(-1, Math.min(1, (Math.max(0, ici - (fin - BORD_PX)) - Math.max(0, debut + BORD_PX - ici)) / BORD_PX)) * vite;

type Suites<T> = {
	/** `dx` : depuis l'appui, ce que les pistes ont défilé compris. Rend false quand ce qu'on tirait n'existe plus. */
	bouger: (objet: T, dx: number, y: number) => boolean;
	/** Le geste est fini, gardé ou non. Vient avant `lacher`. */ oublier: () => void;
	lacher: (objet: T) => void;
	/** Près du haut ou du bas, les pistes défilent aussi. */ enHauteur?: (objet: T) => boolean;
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
	const enHauteurIci = useRef(suites.enHauteur);
	enHauteurIci.current = suites.enHauteur;
	useEffect(() => {
		if (tire === null || cadre === undefined) return;
		let image = 0;
		const defiler = () => {
			image = requestAnimationFrame(defiler);
			const [vue, actuel] = [cadre.current, geste.current];
			if (vue === null || actuel === null) return;
			const { left, right, top, bottom } = vue.getBoundingClientRect();
			const avant = [vue.scrollLeft, vue.scrollTop];
			const enX = defilement(actuel.iciX, vue.querySelector('.piste-nom')?.getBoundingClientRect().right ?? left, right, VITE_PX);
			if (enX !== 0) vue.scrollLeft += enX;
			const enY = enHauteurIci.current?.(actuel.objet) ? defilement(actuel.iciY, vue.querySelector('.piste.haut')?.getBoundingClientRect().bottom ?? top, bottom, VITE_EN_HAUTEUR_PX) : 0;
			if (enY !== 0) vue.scrollTop += enY;
			if (vue.scrollLeft !== avant[0] || vue.scrollTop !== avant[1]) suivreIci.current(actuel);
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
