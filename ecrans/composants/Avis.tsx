import { X } from 'lucide-react';
import { createContext, use, useCallback, useEffect, useLayoutEffect, useRef, useState, type FocusEvent, type ReactNode, type RefObject } from 'react';
import { createPortal, flushSync } from 'react-dom';
import { ANNULER, FERMER } from '../textes/composants.ts';
import { fr } from '../textes/francais.ts';
import { BoutonIcone } from './Bouton.tsx';
import { garderClavier } from './clavier.ts';
import { useFenetreDevant } from './fenetres.ts';
import './avis.css';

type Geste = { nom: string; faire: () => void };
type Message = { rang: number; texte: string; annuler?: () => void; gestes?: Geste[]; erreur?: boolean; reste?: boolean };
type Dire = (texte: string, options?: Omit<Message, 'rang' | 'texte'>) => () => void;
const Avis = createContext<Dire>(() => () => {});
const DUREE_MS = 4000;
const DUREE_ANNULER_MS = 10_000;

/** Dit en bas de l'écran ce qui vient de se passer. Un texte vide retire l'avis en place. annuler : le geste se défait d'un bouton. gestes : d'autres boutons que celui-là. reste : à lire en entier, jusqu'à ce qu'on le ferme. Rend de quoi retirer cet avis-là, s'il est encore en place. */
export const useAvis = (): Dire => use(Avis);

/** `barre` tient le bas de l'écran, au-dessus de ce que mesure `dessous` : un avis se pose plus haut, sans la cacher. */
export function useBasOccupe(barre: RefObject<HTMLElement | null>, dessous: string): void {
	useLayoutEffect(() => {
		const { style } = document.documentElement;
		const veille = new ResizeObserver(() => style.setProperty('--bas-occupe', `calc(${barre.current!.offsetHeight}px + ${dessous})`));
		veille.observe(barre.current!);
		return () => { veille.disconnect(); style.removeProperty('--bas-occupe'); };
	}, [barre, dessous]);
}

export function FournirAvis({ children }: { children: ReactNode }) {
	const [message, setMessage] = useState<Message | null>(null);
	const [survole, setSurvole] = useState(false);
	const rang = useRef(0);
	const couche = useRef<HTMLDivElement>(null);
	/** Ce qui avait le clavier avant qu'il entre dans l'avis. */
	const venuDe = useRef<HTMLElement | null>(null);
	const dire = useCallback<Dire>((texte, options = {}) => {
		const dit = ++rang.current;
		const retirer = () => {
			if (dit !== rang.current) return;
			if (couche.current) garderClavier(couche.current, [venuDe.current])();
			// Retiré sous la souris, il ne la verrait jamais partir, et l'avis suivant resterait affiché.
			setSurvole(false);
			setMessage(null);
		};
		if (texte === '') retirer(); else setMessage({ rang: dit, texte, ...options });
		return retirer;
	}, []);
	const devant = useFenetreDevant();
	const gestes: Geste[] = message?.annuler ? [{ nom: ANNULER, faire: message.annuler }] : message?.gestes ?? [];
	const fermer = () => {
		const rendre = couche.current && garderClavier(couche.current, [venuDe.current, devant]);
		flushSync(() => { setSurvole(false); setMessage(null); });
		rendre?.();
	};

	useEffect(() => {
		// La fenêtre qui portait l'avis vient de se fermer : il se repose juste après, sur la page.
		if (message === null || !couche.current?.isConnected) return;
		if (!couche.current.matches(':popover-open')) couche.current.showPopover();
	}, [message, devant]);
	useEffect(() => {
		if (message === null || survole || message.erreur || message.reste) return;
		const minuteur = setTimeout(fermer, message.annuler || message.gestes ? DUREE_ANNULER_MS : DUREE_MS);
		return () => clearTimeout(minuteur);
	}, [message, survole]);

	const surFocus = ({ relatedTarget, currentTarget }: FocusEvent) => {
		setSurvole(true);
		if (!currentTarget.contains(relatedTarget as Node | null)) venuDe.current = relatedTarget as HTMLElement | null;
	};

	return (
		<Avis value={dire}>
			{children}
			<p className="lu-seulement" role="status">{message && fr(message.texte)}</p>
			{message && createPortal(
				<div ref={couche} popover="manual" className="avis" data-erreur={message.erreur || undefined} onPointerEnter={() => setSurvole(true)} onPointerLeave={() => setSurvole(false)} onFocus={surFocus} onBlur={() => setSurvole(false)}>
					<span>{fr(message.texte)}</span>
					{/* Fermé d'abord : le geste peut à son tour dire quelque chose. « annuler » : le raccourci du même nom clique ce bouton-là, et lui seul. */}
					{gestes.length > 0 && <div className="gestes">{gestes.map(({ nom, faire }) => <button key={nom} type="button" className={message.annuler && 'annuler'} onClick={() => { fermer(); faire(); }}>{fr(nom)}</button>)}</div>}
					<BoutonIcone icone={X} nom={FERMER} onClick={fermer} />
				</div>, devant ?? document.body)}
		</Avis>
	);
}
