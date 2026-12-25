// Les pistes sous la vidéo : une règle en secondes, une tête de lecture, et un rail par piste.
import { memo, useLayoutEffect, useRef, type CSSProperties, type HTMLAttributes, type KeyboardEvent, type PointerEvent, type ReactNode, type RefObject } from 'react';
import { useBasOccupe } from '../composants/Avis.tsx';
import { fr } from '../textes/francais.ts';
import { duree, horloge } from '../textes/temps.ts';
import { INSTANT, PISTES } from '../textes/video.ts';
import { useInstant } from './useInstant.ts';
import type { Lecteur } from './useLecteur.ts';
import './pistes.css';

export type Repere = { cle: string; instantS: number; nom: string; ouvert: boolean; aller: () => void };

const PAS = [1, 2, 5, 10, 15, 30, 60, 120, 300, 600, 900, 1800, 3600, 7200];
const graduations = (dureeS: number, combien: number) => {
	const pas = PAS.find((possible) => dureeS / possible <= combien) ?? PAS.at(-1)!;
	return Array.from({ length: Math.floor(dureeS / pas) + 1 }, (_, rang) => rang * pas).filter((instant) => instant < dureeS * 0.92);
};
export const partDe = (instantS: number, dureeS: number) => `${dureeS > 0 ? Math.min(100, (instantS / dureeS) * 100) : 0}%`;

/** Où pointe la souris ou le doigt sur un rail, en secondes. */
export function instantSous(evenement: { clientX: number; currentTarget: Element }, dureeS: number): number {
	const { left, width } = evenement.currentTarget.getBoundingClientRect();
	return Math.max(0, Math.min(dureeS, ((evenement.clientX - left) / width) * dureeS));
}

/** Ce qui fait glisser la lecture : la règle, l'image et la voix. */
export function balayer(lecteur: Lecteur) {
	const suivre = (evenement: PointerEvent) => lecteur.aller(instantSous(evenement, lecteur.dureeS));
	// Pistes agrandies : le doigt les fait défiler, et ne place le trait qu'en touchant.
	const defile = ({ pointerType, currentTarget }: PointerEvent) => pointerType === 'touch' && currentTarget.closest('[data-agrandi]') !== null;
	return {
		onPointerDown: (evenement: PointerEvent) => { if (evenement.button !== 0) return; evenement.currentTarget.setPointerCapture(evenement.pointerId); if (!defile(evenement)) suivre(evenement); },
		onPointerMove: (evenement: PointerEvent) => { if (evenement.currentTarget.hasPointerCapture(evenement.pointerId) && !defile(evenement)) suivre(evenement); },
		onPointerUp: (evenement: PointerEvent) => { if (defile(evenement)) suivre(evenement); },
	};
}

function Tete({ lecteur, zoom, cadre }: { lecteur: Lecteur; zoom: number; cadre: RefObject<HTMLDivElement | null> }) {
	const tete = useRef<HTMLDivElement>(null);
	useLayoutEffect(() => {
		const placer = () => {
			if (tete.current === null) return;
			tete.current.style.left = partDe(lecteur.instant(), lecteur.dureeS);
			const vue = cadre.current;
			if (zoom === 1 || vue === null) return;
			const noms = tete.current.parentElement!.offsetLeft;
			const ici = tete.current.offsetLeft - vue.scrollLeft;
			// La lecture sort de la vue agrandie : on tourne la page, comme une partition.
			if (lecteur.lecture && (ici < 0 || ici > vue.clientWidth - noms)) vue.scrollLeft = tete.current.offsetLeft;
			// Le nom des pistes reste collé à gauche : le trait ne passe pas dessus.
			tete.current.style.visibility = tete.current.offsetLeft < vue.scrollLeft ? 'hidden' : '';
		};
		placer();
		const arreter = lecteur.suivre(placer);
		const vue = cadre.current;
		vue?.addEventListener('scroll', placer, { passive: true });
		return () => { arreter(); vue?.removeEventListener('scroll', placer); if (tete.current) tete.current.style.visibility = ''; };
	}, [lecteur, zoom, cadre]);
	return <div ref={tete} className="tete" aria-hidden />;
}

function Regle({ lecteur, reperes, marques, zoom }: { lecteur: Lecteur; reperes: Repere[]; marques: ReactNode; zoom: number }) {
	const { dureeS } = lecteur;
	const instant = useInstant(lecteur, 0.1);
	const surTouche = (evenement: KeyboardEvent) => {
		const court = evenement.shiftKey ? 5 : 1;
		const pas = { ArrowRight: court, ArrowUp: court, ArrowLeft: -court, ArrowDown: -court, PageUp: 10, PageDown: -10, Home: -dureeS, End: dureeS }[evenement.key];
		if (pas === undefined) return;
		evenement.preventDefault();
		lecteur.aller(lecteur.instant() + pas);
	};
	return (
		<div className="regle">
			<div className="graduations" role="slider" tabIndex={0} aria-label={INSTANT} aria-valuemin={0} aria-valuemax={Math.round(dureeS)}
				aria-valuenow={Math.round(instant)} aria-valuetext={fr(duree(instant, { dixieme: true }))} onKeyDown={surTouche} {...balayer(lecteur)}>
				{graduations(dureeS, 10 * zoom).map((graduation) => <span key={graduation} style={{ left: partDe(graduation, dureeS) }}>{horloge(graduation, { long: dureeS >= 3600 })}</span>)}
			</div>
			{reperes.map(({ cle, instantS, nom, ouvert, aller }) => <button key={cle} type="button" className="repere" data-ouvert={ouvert || undefined} style={{ left: partDe(instantS, dureeS) }} aria-label={fr(nom)} onClick={aller}><i aria-hidden /></button>)}
			{marques}
		</div>
	);
}

type PropsPiste = HTMLAttributes<HTMLDivElement> & { nom: string; /** Un bouton devant le nom. */ commande?: ReactNode };
export function Piste({ nom, commande, className = '', children, ...reste }: PropsPiste) {
	return <div className={`piste ${className}`} {...reste}><span className="piste-nom">{commande}<span className="coupe">{fr(nom)}</span></span><div className="rail">{children}</div></div>;
}

type PropsPistes = { lecteur: Lecteur; reperes: Repere[]; /** Ce qui se pose d'autre sur la règle du temps. */ marques?: ReactNode; /** 1 : toute la vidéo tient dans la largeur. */ zoom?: number; outils?: ReactNode; surTouche?: (evenement: KeyboardEvent) => void; children: ReactNode };
export function Pistes({ lecteur, reperes, marques, zoom = 1, outils, surTouche, children }: PropsPistes) {
	const bande = useRef<HTMLElement>(null);
	const cadre = useRef<HTMLDivElement>(null);
	// Les commandes du lecteur sont juste au-dessus de la bande : un avis les laisse libres aussi.
	useBasOccupe(bande, 'var(--outils)');
	return (
		<section ref={bande} className="pistes" aria-label={PISTES} onKeyDown={surTouche}>
			{outils}
			<div ref={cadre} className="pistes-defile">
				<div className="pistes-large" data-agrandi={zoom > 1 || undefined} style={{ '--zoom-pistes': zoom } as CSSProperties}>
					<div className="piste haut"><span className="piste-nom" /><Regle lecteur={lecteur} reperes={reperes} marques={marques} zoom={zoom} /></div>
					{children}
					<div className="couche-tete" aria-hidden><Tete lecteur={lecteur} zoom={zoom} cadre={cadre} /></div>
				</div>
			</div>
		</section>
	);
}

/** Une forme d'onde, étirée à la largeur de son conteneur. Gardée telle quelle pendant un glissement : la redessiner coûte des millisecondes à chaque image. */
export const Onde = memo(function Onde({ pics }: { pics: number[] }) {
	return (
		<svg className="onde" viewBox={`0 0 ${pics.length} 100`} preserveAspectRatio="none" aria-hidden>
			<path vectorEffect="non-scaling-stroke" d={pics.map((pic, rang) => { const haut = Math.max(3, pic * 92); return `M${rang + 0.5} ${50 - haut / 2}v${haut}`; }).join('')} />
		</svg>
	);
});
