// Le point montré sur l'image. En saisie, il se déplace aux flèches, ou en touchant l'image.
import type { CSSProperties, KeyboardEvent } from 'react';
import * as T from '../../../textes/retours.ts';

type Point = { x: number; y: number };
const PAS = 0.02;
const GRAND_PAS = 0.1;
const borner = (valeur: number) => Math.round(Math.max(0, Math.min(1, valeur)) * 1000) / 1000;

export function PointImage({ point, deplacer, rendre }: { point: Point; deplacer?: (point: Point) => void; rendre?: () => void }) {
	const style = { left: `${point.x * 100}%`, top: `${point.y * 100}%` } as CSSProperties;
	if (!deplacer) return <span className="point-image" style={style} aria-hidden />;
	const surTouche = (evenement: KeyboardEvent) => {
		const pas = evenement.shiftKey ? GRAND_PAS : PAS;
		const sens = { ArrowLeft: [-pas, 0], ArrowRight: [pas, 0], ArrowUp: [0, -pas], ArrowDown: [0, pas] }[evenement.key];
		if (evenement.key === 'Enter' || evenement.key === 'Escape') { evenement.preventDefault(); evenement.stopPropagation(); return rendre?.(); }
		if (!sens) return;
		evenement.preventDefault();
		deplacer({ x: borner(point.x + sens[0]), y: borner(point.y + sens[1]) });
	};
	return <button type="button" className="point-image saisi" style={style} aria-label={T.endroit(point.x, point.y)} onKeyDown={surTouche} />;
}
