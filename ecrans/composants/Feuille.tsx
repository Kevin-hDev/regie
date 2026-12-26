import { X } from 'lucide-react';
import { useId, useLayoutEffect, useRef, type ReactNode } from 'react';
import { FERMER } from '../textes/composants.ts';
import { fr } from '../textes/francais.ts';
import { BoutonIcone } from './Bouton.tsx';
import { ouvrirFenetre } from './fenetres.ts';
import './feuille.css';

type Props = { titre: string; quandFerme: () => void; children: ReactNode; actions?: ReactNode; large?: boolean; gardee?: boolean };

/** Une fenêtre au-dessus de la page. Échap, la croix ou un clic à côté la ferment, et le focus revient d'où il venait. `gardee` : le clic à côté ne compte pas. */
export function Feuille({ titre, quandFerme, children, actions, large = false, gardee = false }: Props) {
	const id = useId();
	const fenetre = useRef<HTMLDialogElement>(null);
	useLayoutEffect(() => ouvrirFenetre(fenetre.current!), []);
	return (
		<dialog ref={fenetre} tabIndex={-1} className="feuille" data-large={large || undefined} aria-labelledby={id} onCancel={(evenement) => { evenement.preventDefault(); quandFerme(); }} onPointerDown={({ target, currentTarget }) => { if (target === currentTarget && !gardee) quandFerme(); }}>
			<div>
				<header><h2 id={id} className="coupe">{fr(titre)}</h2><BoutonIcone icone={X} nom={FERMER} onClick={quandFerme} /></header>
				<div className="defile corps-feuille">{children}</div>
				{actions && <footer>{actions}</footer>}
			</div>
		</dialog>
	);
}
