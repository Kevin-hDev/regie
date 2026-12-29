// Le volume moment par moment, dessiné sur le morceau : chaque point se tire à la souris, au doigt ou aux flèches.
import { useRef, type KeyboardEvent, type PointerEvent } from 'react';
import { partDe } from '../../../lecteur/Pistes.tsx';
import { VOLUME_MAX_DB, VOLUME_MIN_DB } from '../../../plateforme/contrat/bornes.ts';
import type { PointVolume } from '../../../plateforme/contrat/PointVolume.ts';
import type { Volume } from '../../../plateforme/contrat/Volume.ts';
import { fr } from '../../../textes/francais.ts';
import { db, volumeA } from '../../../textes/musique.ts';
import { horloge } from '../../../textes/temps.ts';
import { PAS_DB, deplacerPoint, retirerPoint } from './volume.ts';

export const PLAGE_DB = VOLUME_MAX_DB - VOLUME_MIN_DB;
/** La hauteur d'une onde dit son volume. */
export const ampleurDe = (volume: Volume): number => (typeof volume === 'number' ? 0.12 + 0.88 * ((volume - VOLUME_MIN_DB) / PLAGE_DB) : 0.7);
const hauteur = (niveau: number) => ((VOLUME_MAX_DB - niveau) / PLAGE_DB) * 100;

export type GestesVolume = { essayer: (volume: Volume, glisse: boolean) => void; lacher: () => void; abandonner: () => void };
/** debutS et dureeS : la place et la longueur du morceau, en secondes de la vidéo ; les points se comptent depuis debutS. */
type Props = { points: PointVolume[]; debutS: number; dureeS: number; /** Absent : la ligne se regarde seulement. */ gestes?: GestesVolume };

export function LigneVolume({ points, debutS, dureeS, gestes }: Props) {
	const cadre = useRef<HTMLDivElement>(null);
	const tirer = (evenement: PointerEvent, rang: number) => {
		evenement.stopPropagation();
		if (!gestes || cadre.current === null || !evenement.currentTarget.hasPointerCapture(evenement.pointerId)) return;
		const { left, top, width, height } = cadre.current.getBoundingClientRect();
		gestes.essayer(deplacerPoint(points, rang, ((evenement.clientX - left) / width) * dureeS, VOLUME_MAX_DB - ((evenement.clientY - top) / height) * PLAGE_DB, dureeS), true);
	};
	const surTouche = (evenement: KeyboardEvent, rang: number, { t, db: niveau }: PointVolume) => {
		if (!gestes || evenement.metaKey || evenement.ctrlKey || evenement.altKey) return;
		const retire = evenement.key === 'Delete' || evenement.key === 'Backspace';
		const pas = { ArrowLeft: [-0.1, 0], ArrowRight: [0.1, 0], ArrowUp: [0, PAS_DB], ArrowDown: [0, -PAS_DB] }[evenement.key];
		if (!retire && pas === undefined) return;
		// Sinon, Suppr retirerait le morceau entier.
		evenement.preventDefault();
		evenement.stopPropagation();
		if (pas !== undefined) return gestes.essayer(deplacerPoint(points, rang, t + pas[0], niveau + pas[1], dureeS), false);
		const suite = retirerPoint(points, rang);
		// Le clavier reste sur la ligne ; quand elle disparaît, il revient au morceau.
		const bouton = evenement.currentTarget;
		if (typeof suite === 'number') bouton.closest('.morceau')?.querySelector<HTMLElement>('.morceau-corps')?.focus();
		else if (rang === points.length - 1) (bouton.previousElementSibling as HTMLElement).focus();
		gestes.essayer(suite, false);
	};
	const ligne = [[0, points[0].db], ...points.map(({ t, db: niveau }) => [(t / dureeS) * 100, niveau]), [100, points.at(-1)!.db]];
	return (
		<div ref={cadre} className="ligne-volume">
			<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden><polyline vectorEffect="non-scaling-stroke" points={ligne.map(([x, niveau]) => `${x},${hauteur(niveau)}`).join(' ')} /></svg>
			{gestes && points.map((point, rang) => (
				<button
					key={rang} type="button" className="point-volume" role="slider" aria-label={fr(volumeA(horloge(debutS + point.t, { dixieme: true })))} aria-valuemin={VOLUME_MIN_DB} aria-valuemax={VOLUME_MAX_DB} aria-valuenow={point.db} aria-valuetext={db(point.db)}
					style={{ left: partDe(point.t, dureeS), top: `${hauteur(point.db)}%` }}
					onPointerDown={(evenement) => { evenement.stopPropagation(); if (evenement.button === 0) evenement.currentTarget.setPointerCapture(evenement.pointerId); }}
					onPointerMove={(evenement) => tirer(evenement, rang)} onPointerUp={gestes.lacher} onPointerCancel={gestes.abandonner} onKeyDown={(evenement) => surTouche(evenement, rang, point)}
				><i aria-hidden /></button>
			))}
		</div>
	);
}
