// Ce qui se dessine sur une piste, d'un seul tenant : 500 plans et leurs images coûteraient trop cher à la page un par un.
import { memo, useEffect, useLayoutEffect, useRef } from 'react';
import { partDe } from '../../../lecteur/Pistes.tsx';
import type { Vue } from './echelle.ts';

/** `trait`, `fond` et `bord` viennent de la feuille de style, dans le thème du moment. */
export type Feuille = { c: CanvasRenderingContext2D; vue: Vue; pxParS: number; hauteur: number; trait: string; fond: string; bord: string };
/** Aucun navigateur ne tient une toile plus large. */
const COTE_MAX = 16_384;

type Props = { vue: Vue; porteeS: number; peindre: (feuille: Feuille) => void; /** Une image ou un son vient d'arriver. */ suivre: (quand: () => void) => () => void; className?: string };
export const Toile = memo(function Toile({ vue, porteeS, peindre, suivre, className = '' }: Props) {
	const toile = useRef<HTMLCanvasElement>(null);
	const refaire = useRef(() => {});
	refaire.current = () => {
		const element = toile.current;
		const c = element?.getContext('2d');
		const { width, height } = element?.getBoundingClientRect() ?? { width: 0, height: 0 };
		if (!element || !c || width === 0) return;
		const finesse = Math.min(devicePixelRatio, COTE_MAX / width);
		// Changer sa taille efface la toile, et coûte même quand elle ne change pas.
		const [l, h] = [Math.round(width * finesse), Math.round(height * finesse)];
		if (element.width !== l || element.height !== h) Object.assign(element, { width: l, height: h });
		c.setTransform(finesse, 0, 0, finesse, 0, 0);
		c.clearRect(0, 0, width, height);
		const { color: trait, outlineColor: fond, borderTopColor: bord } = getComputedStyle(element);
		peindre({ c, vue, pxParS: width / (vue.aS - vue.deS), hauteur: height, trait, fond, bord });
	};
	useLayoutEffect(() => refaire.current());
	useEffect(() => {
		let image = 0;
		const demander = () => { cancelAnimationFrame(image); image = requestAnimationFrame(() => refaire.current()); };
		const theme = matchMedia('(prefers-color-scheme: light)');
		theme.addEventListener('change', demander);
		const taille = new ResizeObserver(demander);
		taille.observe(toile.current!);
		const arreter = suivre(demander);
		return () => { cancelAnimationFrame(image); theme.removeEventListener('change', demander); taille.disconnect(); arreter(); };
	}, [suivre]);
	return <canvas ref={toile} className={`peinture ${className}`} style={{ left: partDe(vue.deS, porteeS), width: partDe(vue.aS - vue.deS, porteeS) }} aria-hidden />;
});
