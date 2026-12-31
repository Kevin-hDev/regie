// Les pistes sous la vidéo : une règle en secondes, une tête de lecture, et un rail par piste.
import { memo, useLayoutEffect, useRef, type CSSProperties, type HTMLAttributes, type KeyboardEvent, type PointerEvent, type ReactNode, type RefObject } from 'react';
import { useBasOccupe } from '../composants/Avis.tsx';
import { fr } from '../textes/francais.ts';
import { duree, horloge } from '../textes/temps.ts';
import { INSTANT, PISTES } from '../textes/video.ts';
import { graduations } from './graduations.ts';
import { useInstant } from './useInstant.ts';
import type { Lecteur } from './useLecteur.ts';
import './pistes.css';

/** Un instant écrit sous la règle. */
export type Trait = { instantS: number; texte: string };
export type Repere = { cle: string; instantS: number; nom: string; ouvert: boolean; aller: () => void };

export const partDe = (instantS: number, dureeS: number) => `${dureeS > 0 ? Math.min(100, (instantS / dureeS) * 100) : 0}%`;

/** Où pointe la souris ou le doigt sur un rail, en secondes. */
export function instantSous(evenement: { clientX: number; currentTarget: Element }, dureeS: number): number {
	const { left, width } = evenement.currentTarget.getBoundingClientRect();
	return Math.max(0, Math.min(dureeS, ((evenement.clientX - left) / width) * dureeS));
}

/** Ce qui fait glisser la lecture : la règle, l'image et la voix. `porteeS` : ce que la largeur du rail représente. */
export function balayer(lecteur: Lecteur, porteeS = lecteur.dureeS) {
	const suivre = (evenement: PointerEvent) => lecteur.aller(instantSous(evenement, porteeS));
	// Pistes agrandies : le doigt les fait défiler, et ne place le trait qu'en touchant.
	const defile = ({ pointerType, currentTarget }: PointerEvent) => pointerType === 'touch' && currentTarget.closest('[data-agrandi]') !== null;
	return {
		onPointerDown: (evenement: PointerEvent) => { if (evenement.button !== 0) return; evenement.currentTarget.setPointerCapture(evenement.pointerId); if (!defile(evenement)) suivre(evenement); },
		onPointerMove: (evenement: PointerEvent) => { if (evenement.currentTarget.hasPointerCapture(evenement.pointerId) && !defile(evenement)) suivre(evenement); },
		onPointerUp: (evenement: PointerEvent) => { if (defile(evenement)) suivre(evenement); },
	};
}

function Tete({ lecteur, porteeS, zoom, cadre }: { lecteur: Lecteur; porteeS: number; zoom: number; cadre: RefObject<HTMLDivElement | null> }) {
	const tete = useRef<HTMLDivElement>(null);
	useLayoutEffect(() => {
		const placer = () => {
			if (tete.current === null) return;
			// À 0:00, la moitié gauche du trait passerait sous les noms des pistes : on le cale au bord.
			tete.current.style.left = `max(calc(var(--e1) / 2), ${partDe(lecteur.instant(), porteeS)})`;
			const vue = cadre.current;
			if (zoom === 1 || vue === null) return;
			const noms = tete.current.parentElement!.offsetLeft;
			const ici = tete.current.offsetLeft - vue.scrollLeft;
			// La lecture sort de la vue agrandie : on tourne la page, comme une partition.
			if (lecteur.lecture && (ici < 0 || ici > vue.clientWidth - noms)) vue.scrollLeft = tete.current.offsetLeft;
			// Le nom des pistes reste collé à gauche : le trait ne passe pas dessus.
			tete.current.style.visibility = tete.current.offsetLeft + tete.current.offsetWidth <= vue.scrollLeft ? 'hidden' : '';
		};
		placer();
		const arreter = lecteur.suivre(placer);
		const vue = cadre.current;
		vue?.addEventListener('scroll', placer, { passive: true });
		return () => { arreter(); vue?.removeEventListener('scroll', placer); if (tete.current) tete.current.style.visibility = ''; };
	}, [lecteur, porteeS, zoom, cadre]);
	return <div ref={tete} className="tete" aria-hidden />;
}

type PropsRegle = { lecteur: Lecteur; reperes: Repere[]; marques: ReactNode; porteeS: number; traits: Trait[]; pas: [court: number, long: number] };
function Regle({ lecteur, reperes, marques, porteeS, traits, pas: [pasCourt, pasLong] }: PropsRegle) {
	const { dureeS } = lecteur;
	const instant = useInstant(lecteur, 0.1);
	const surTouche = (evenement: KeyboardEvent) => {
		const court = evenement.shiftKey ? pasLong : pasCourt;
		const pas = { ArrowRight: court, ArrowUp: court, ArrowLeft: -court, ArrowDown: -court, PageUp: 10, PageDown: -10, Home: -dureeS, End: dureeS }[evenement.key];
		// Un clic lui laisse le clavier : Alt et une flèche restent à l'écran, qui y déplace ce qu'on a choisi.
		if (pas === undefined || evenement.altKey) return;
		evenement.preventDefault();
		lecteur.aller(lecteur.instant() + pas);
	};
	return (
		<div className="regle">
			<div className="graduations" role="slider" tabIndex={0} aria-label={INSTANT} aria-valuemin={0} aria-valuemax={Math.round(dureeS)}
				aria-valuenow={Math.round(instant)} aria-valuetext={fr(duree(instant, { dixieme: true }))} onKeyDown={surTouche} {...balayer(lecteur, porteeS)}>
				{traits.map(({ instantS, texte }) => <span key={instantS} style={{ left: partDe(instantS, porteeS) }}>{texte}</span>)}
			</div>
			{reperes.map(({ cle, instantS, nom, ouvert, aller }) => <button key={cle} type="button" className="repere" data-ouvert={ouvert || undefined} style={{ left: partDe(instantS, porteeS) }} aria-label={fr(nom)} onClick={aller}><i aria-hidden /></button>)}
			{marques}
		</div>
	);
}

type PropsPiste = HTMLAttributes<HTMLDivElement> & { nom: string; /** Un bouton devant le nom. */ commande?: ReactNode };
export function Piste({ nom, commande, className = '', children, ...reste }: PropsPiste) {
	return <div className={`piste ${className}`} {...reste}><span className="piste-nom">{commande}<span className="coupe">{fr(nom)}</span></span><div className="rail">{children}</div></div>;
}

type PropsPistes = {
	lecteur: Lecteur; reperes: Repere[]; /** Ce qui se pose d'autre sur la règle du temps. */ marques?: ReactNode; /** 1 : toute la vidéo tient dans la largeur. */ zoom?: number;
	outils?: ReactNode; surTouche?: (evenement: KeyboardEvent) => void; children: ReactNode;
	/** Ce que la largeur entière représente, quand du vide suit la fin. */ porteeS?: number; /** Ce qui défile. */ cadre?: RefObject<HTMLDivElement | null>;
	traits?: Trait[]; /** Ce que les flèches font sur la règle, sans et avec Maj, en secondes. */ pas?: [court: number, long: number];
};
export function Pistes({ lecteur, reperes, marques, zoom = 1, outils, surTouche, children, porteeS = lecteur.dureeS, cadre: cadreVoulu, traits, pas = [1, 5] }: PropsPistes) {
	const bande = useRef<HTMLElement>(null);
	const cadreIci = useRef<HTMLDivElement>(null);
	const cadre = cadreVoulu ?? cadreIci;
	const ecrits = traits ?? graduations(porteeS, 10 * zoom).map((instantS) => ({ instantS, texte: horloge(instantS, { long: porteeS >= 3600 }) }));
	// Les commandes du lecteur sont juste au-dessus de la bande : un avis les laisse libres aussi.
	useBasOccupe(bande, 'var(--outils)');
	return (
		<section ref={bande} className="pistes" aria-label={PISTES} onKeyDown={surTouche}>
			{outils}
			<div ref={cadre} className="pistes-defile">
				<div className="pistes-large" data-agrandi={zoom > 1 || undefined} style={{ '--zoom-pistes': zoom } as CSSProperties}>
					<div className="piste haut"><span className="piste-nom" /><Regle lecteur={lecteur} reperes={reperes} marques={marques} porteeS={porteeS} traits={ecrits} pas={pas} /></div>
					{children}
					<div className="couche-tete" aria-hidden><Tete lecteur={lecteur} porteeS={porteeS} zoom={zoom} cadre={cadre} /></div>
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
