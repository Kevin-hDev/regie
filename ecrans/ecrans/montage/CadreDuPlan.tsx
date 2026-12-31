// Le cadre du plan choisi, sur l'image : le tirer déplace le plan, tirer un coin l'agrandit. Au clavier, les curseurs du volet font pareil.
import type { PointerEvent } from 'react';
import { agrandi, coins, deplace } from '../../montage/cadrer.ts';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import { borner } from '../video/pistes/volume.ts';
import './cadre.css';
import { useCadrageTire } from './useCadrageTire.ts';
import type { EtatMontage } from './useMontage.ts';

/** À cette distance, le plan se colle au centre ou au bord du cadre. */
const AIMANT_PX = 8;

export function CadreDuPlan({ montage, lecteur }: { montage: EtatMontage; lecteur: LecteurMontage }) {
	const { zone, plan, source, prendre, ecouteurs } = useCadrageTire(montage, lecteur);
	const portee = montage.aimant ? AIMANT_PX : 0;
	const pris = plan !== null && plan.id === montage.choisi && source !== null && !lecteur.lecture && !montage.vu.lecture_seule
		? { ...plan, points: coins(plan.cadrage, source, { l: lecteur.format, h: 1 }) } : null;

	const saisir = (evenement: PointerEvent) => {
		if (pris !== null) prendre(evenement, pris.id, ([dx, dy], { width, height }) => () => deplace(pris.cadrage, pris.points, [dx / width, dy / height], [portee / width, portee / height]));
	};
	const saisirCoin = (evenement: PointerEvent) => {
		if (pris === null) return;
		evenement.stopPropagation();
		const { left, top, width, height } = zone.current!.getBoundingClientRect();
		const { x, y, zoom } = pris.cadrage;
		const [deX, deY] = [evenement.clientX - left - (0.5 + x) * width, evenement.clientY - top - (0.5 + y) * height];
		// Un plan poussé hors du cadre peut avoir son centre sous la poignée.
		const rayon = Math.max(AIMANT_PX, Math.hypot(deX, deY));
		prendre(evenement, pris.id, ([dx, dy]) => () => agrandi(pris.cadrage, pris.points, Math.hypot(deX + dx, deY + dy) / rayon, (zoom * portee) / rayon));
	};
	return (
		<div ref={zone} className="cadre-plan" data-pris={pris !== null || undefined} onClick={() => { if (plan !== null) montage.choisir(plan.id); }} onPointerDown={saisir} {...ecouteurs}>
			{pris !== null && (
				<>
					<svg viewBox="0 0 1 1" preserveAspectRatio="none" aria-hidden><polygon points={pris.points.join(' ')} /></svg>
					{/* Hors du cadre, un coin s'attrape au bord : un plan agrandi garde ses quatre poignées. */}
					{pris.points.map(([x, y], rang) => <i key={rang} aria-hidden style={{ left: `${borner(x, 0, 1) * 100}%`, top: `${borner(y, 0, 1) * 100}%` }} onPointerDown={saisirCoin} />)}
				</>
			)}
		</div>
	);
}
