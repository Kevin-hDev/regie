// Ce qui est posé sur l'image se prend sur l'image : cliquer le choisit, le tirer le déplace, un coin l'agrandit, la poignée le tourne. Au clavier, les curseurs du volet font pareil.
import { RotateCw } from 'lucide-react';
import { useEffect, useRef, useState, useSyncExternalStore, type PointerEvent } from 'react';
import { chargerPolicesDe } from '../../../montage/chargerPolices.ts';
import type { Point } from '../../../montage/cadrer.ts';
import type { LecteurMontage } from '../../../montage/useLecteurMontage.ts';
import { useGlisser } from '../../video/pistes/useGlisser.ts';
import type { Calcul } from '../reglages/regler.ts';
import type { EtatMontage } from '../useMontage.ts';
import { useAdressesPolices } from '../usePolices.ts';
import { boites, type Boite } from './boites.ts';
import { aEcrire } from './SaisieDuTexte.tsx';
import './cadreDessus.css';

/** À cette distance, le centre se colle à celui du cadre. */
const AIMANT_PX = 8;
type Vers = (delta: Point, zone: DOMRect) => Calcul;

export function CadreDuDessus({ montage, lecteur }: { montage: EtatMontage; lecteur: LecteurMontage }) {
	const zone = useRef<HTMLDivElement>(null);
	const voulu = useRef<Calcul>(() => []);
	// Redessiner quand le trait entre ou sort de quelque chose, pas à chaque image.
	const [instant, noter] = useState(lecteur.instant);
	useSyncExternalStore(lecteur.suivre, () => {
		const t = lecteur.instant();
		const vus = boites(montage.vu.montage, t, lecteur.format).map(({ id }) => id).join(' ');
		if (vus !== boites(montage.vu.montage, instant, lecteur.format).map(({ id }) => id).join(' ')) queueMicrotask(() => noter(t));
		return vus;
	});
	const { tire, prendre, ecouteurs } = useGlisser<{ y: number; vers: Vers }>(zone, {
		bouger: ({ y, vers }, dx, yIci) => {
			if (zone.current === null) return false;
			voulu.current = vers([dx, yIci - y], zone.current.getBoundingClientRect());
			montage.essayer(voulu.current(montage.base.montage) as never);
			return true;
		},
		oublier: montage.abandonner,
		lacher: () => montage.faire('cadrer', voulu.current(montage.actuel().montage) as never),
	});
	// Une police arrivée change la taille du texte : les cadres se remesurent.
	const [, remesurer] = useState(0);
	const polices = useAdressesPolices();
	useEffect(() => { void chargerPolicesDe(montage.vu.montage, polices).then(() => remesurer((rang) => rang + 1)); }, [montage.vu.montage, polices]);
	const fige = montage.vu.lecture_seule;
	const vues = lecteur.lecture ? [] : boites(montage.vu.montage, lecteur.instant(), lecteur.format);

	const saisir = (evenement: PointerEvent, vers: Vers) => {
		evenement.stopPropagation();
		if (fige) return;
		// La zone laisse passer la souris : sans cela, le pointeur sorti de la boîte n'est plus suivi.
		evenement.currentTarget.setPointerCapture(evenement.pointerId);
		prendre(evenement, { y: evenement.clientY, vers });
	};
	const colle = (centre: number, ecart: number, cote: number) => (montage.aimant && Math.abs(centre + ecart - 0.5) * cote < AIMANT_PX ? 0.5 - centre : ecart);
	const deplacer = (boite: Boite): Vers => ([dx, dy], { width, height }) => boite.deplacer(colle(boite.cx, dx / width, width), colle(boite.cy, dy / height, height));
	/** Depuis le centre de la boîte jusqu'au pointeur, en pixels. */
	const bras = (evenement: PointerEvent, { cx, cy }: Boite): Point => {
		const { left, top, width, height } = zone.current!.getBoundingClientRect();
		return [evenement.clientX - left - cx * width, evenement.clientY - top - cy * height];
	};
	const coin = (evenement: PointerEvent, boite: Boite) => {
		const [deX, deY] = bras(evenement, boite);
		const rayon = Math.max(AIMANT_PX, Math.hypot(deX, deY));
		saisir(evenement, ([dx, dy]) => boite.agrandir(Math.hypot(deX + dx, deY + dy) / rayon));
	};
	const tourner = (evenement: PointerEvent, boite: Boite) => {
		const [deX, deY] = bras(evenement, boite);
		const angle = (x: number, y: number) => (Math.atan2(y, x) * 180) / Math.PI;
		saisir(evenement, ([dx, dy]) => {
			const degres = boite.rotation + angle(deX + dx, deY + dy) - angle(deX, deY);
			return boite.tourner!(Math.round(((degres + 540) % 360) - 180));
		});
	};

	return (
		<div ref={zone} className="cadre-dessus" data-tire={tire !== null || undefined} {...ecouteurs}>
			{vues.map((boite) => {
				const choisie = montage.choisi === boite.id;
				return (
					<div key={boite.id} className="boite" data-boite={boite.id} data-choisi={choisie || undefined} style={{ left: `${(boite.cx - boite.l / 2) * 100}%`, top: `${(boite.cy - boite.h / 2) * 100}%`, width: `${boite.l * 100}%`, height: `${boite.h * 100}%`, rotate: `${boite.rotation}deg` }}
						onClick={(evenement) => { evenement.stopPropagation(); montage.choisir(boite.id); }} onDoubleClick={boite.texte ? aEcrire : undefined}
						onPointerDown={(evenement) => { montage.choisir(boite.id); saisir(evenement, deplacer(boite)); }}>
						{choisie && !fige && (
							<>
								{[0, 1, 2, 3].map((rang) => <i key={rang} className="coin" aria-hidden onPointerDown={(evenement) => coin(evenement, boite)} />)}
								{boite.tourner && <i className="tour" aria-hidden onPointerDown={(evenement) => tourner(evenement, boite)}><RotateCw className="icone petite" /></i>}
							</>
						)}
					</div>
				);
			})}
		</div>
	);
}
