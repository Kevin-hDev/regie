import { cloneElement, useEffect, useId, useLayoutEffect, useRef, useState, type ReactElement } from 'react';
import { fr } from '../textes/francais.ts';
import { placer } from './flottant.ts';
import './infobulle.css';

const ATTENTE_MS = 450;
type Ancre = ReactElement<Record<string, unknown> & { onPointerDown?: (evenement: React.PointerEvent) => void }>;

/** Le texte complet d'un élément, au survol et au focus. siCoupe : seulement quand l'élément, ou un texte dedans, est tronqué. */
export function Infobulle({ texte, siCoupe = false, children }: { texte: string; siCoupe?: boolean; children: Ancre }) {
	const id = useId();
	const bulle = useRef<HTMLDivElement>(null);
	const minuteur = useRef(0);
	const [ancre, setAncre] = useState<Element | null>(null);
	const cacher = () => { clearTimeout(minuteur.current); setAncre(null); };
	const montrer = (element: Element, attente: number) => {
		clearTimeout(minuteur.current);
		if (siCoupe && [element, ...element.querySelectorAll('.coupe')].every((un) => un.scrollWidth <= un.clientWidth)) return;
		minuteur.current = window.setTimeout(() => setAncre(element), attente);
	};
	useEffect(() => () => clearTimeout(minuteur.current), []);
	useLayoutEffect(() => {
		if (ancre === null || bulle.current === null || !ancre.isConnected) return;
		bulle.current.showPopover();
		placer(bulle.current, ancre, { centre: true });
	}, [ancre]);
	return (
		<>
			{cloneElement(children, {
				'aria-describedby': ancre !== null && children.props['aria-label'] === undefined ? id : undefined,
				onPointerEnter: (evenement: React.PointerEvent) => { if (evenement.pointerType === 'mouse') montrer(evenement.currentTarget, ATTENTE_MS); },
				onPointerLeave: cacher,
				onPointerDown: (evenement: React.PointerEvent) => { cacher(); children.props.onPointerDown?.(evenement); },
				onFocus: (evenement: React.FocusEvent) => { if (evenement.currentTarget.matches(':focus-visible')) montrer(evenement.currentTarget, 0); },
				onBlur: cacher,
			})}
			{ancre && <div ref={bulle} id={id} popover="manual" role="tooltip" className="infobulle">{fr(texte)}</div>}
		</>
	);
}
