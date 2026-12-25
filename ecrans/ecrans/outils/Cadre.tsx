// La partie de l'image gardée en vertical : un cadre 9:16 qu'on déplace à la souris ou aux flèches.
import { useRef, type KeyboardEvent, type PointerEvent } from 'react';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import type { FichierExamine } from '../../plateforme/contrat/FichierExamine.ts';
import { fr } from '../../textes/francais.ts';
import { CADRE, CADRE_AIDE, cadreOu } from '../../textes/outils.ts';
import { borner, cadre9x16 } from './regles.ts';

export type Point = { x: number; y: number };
const PAS = 0.02;

export function Cadre({ fichier, point, quand }: { fichier: FichierExamine; point: Point; quand: (point: Point) => void }) {
	const plateforme = usePlateforme();
	const largeur = fichier.largeur ?? 16;
	const hauteur = fichier.hauteur ?? 9;
	const { l, h } = cadre9x16(largeur, hauteur);
	const x = borner(point.x, l);
	const y = borner(point.y, h);
	const prise = useRef<{ depuis: Point; x: number; y: number } | null>(null);
	const placer = (vers: Point) => quand({ x: borner(vers.x, l), y: borner(vers.y, h) });
	const surTouche = (evenement: KeyboardEvent) => {
		const pas = evenement.shiftKey ? 5 * PAS : PAS;
		const de = { ArrowLeft: [-pas, 0], ArrowRight: [pas, 0], ArrowUp: [0, -pas], ArrowDown: [0, pas] }[evenement.key];
		if (de === undefined) return;
		evenement.preventDefault();
		placer({ x: x + de[0], y: y + de[1] });
	};
	const prendre = (evenement: PointerEvent<HTMLDivElement>) => {
		evenement.currentTarget.setPointerCapture(evenement.pointerId);
		prise.current = { depuis: { x: evenement.clientX, y: evenement.clientY }, x, y };
	};
	const tirer = (evenement: PointerEvent<HTMLDivElement>) => {
		const tenue = prise.current;
		if (tenue === null) return;
		const image = evenement.currentTarget.parentElement!.getBoundingClientRect();
		placer({ x: tenue.x + (evenement.clientX - tenue.depuis.x) / image.width, y: tenue.y + (evenement.clientY - tenue.depuis.y) / image.height });
	};
	const lacher = () => { prise.current = null; };
	return (
		<div className="cadrage">
			<div className="cadrage-image" style={{ aspectRatio: `${largeur} / ${hauteur}`, '--rapport': largeur / hauteur } as React.CSSProperties}>
				{fichier.affiche !== null && <img src={plateforme.media(fichier.affiche)} alt="" draggable={false} />}
				<div className="cadrage-cadre" role="slider" tabIndex={0} aria-label={CADRE} aria-valuemin={0} aria-valuemax={100} aria-valuenow={Math.round((l < 1 ? x : y) * 100)} aria-valuetext={cadreOu(x, y)}
					style={{ left: `${(x - l / 2) * 100}%`, top: `${(y - h / 2) * 100}%`, width: `${l * 100}%`, height: `${h * 100}%` }}
					onKeyDown={surTouche} onPointerDown={prendre} onPointerMove={tirer} onPointerUp={lacher} onPointerCancel={lacher} />
			</div>
			<p className="discret petit">{fr(CADRE_AIDE)}</p>
		</div>
	);
}
