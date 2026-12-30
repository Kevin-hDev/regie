import { X } from 'lucide-react';
import { useId, useLayoutEffect, useRef, type KeyboardEvent, type ReactNode } from 'react';
import { FERMER } from '../textes/composants.ts';
import { fr } from '../textes/francais.ts';
import { BoutonIcone } from './Bouton.tsx';
import { ouvrirFenetre } from './fenetres.ts';
import './feuille.css';

type Props = { titre: string; quandFerme: () => void; children: ReactNode; actions?: ReactNode; large?: boolean; gardee?: boolean; valider?: () => void };

/** Une fenêtre au-dessus de la page. Échap, la croix ou un clic à côté la ferment, et le focus revient d'où il venait. `gardee` : le clic à côté ne compte pas, comme le second d'un double clic sur le bouton qui l'ouvre.
    `valider` : ce que fait Entrée depuis n'importe quel réglage. Sur un bouton, elle fait ce que dit ce bouton ; celui qui a un rôle (choix, interrupteur) est un réglage. */
export function Feuille({ titre, quandFerme, children, actions, large = false, gardee = false, valider }: Props) {
	const id = useId();
	const fenetre = useRef<HTMLDialogElement>(null);
	useLayoutEffect(() => ouvrirFenetre(fenetre.current!), []);
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key !== 'Enter' || evenement.nativeEvent.isComposing || (evenement.target as Element).closest('header, footer, button:not([role])') !== null) return;
		evenement.preventDefault();
		if (!evenement.repeat) valider!();
	};
	return (
		<dialog ref={fenetre} tabIndex={-1} className="feuille" data-large={large || undefined} aria-labelledby={id} onKeyDown={valider && surTouche} onCancel={(evenement) => { evenement.preventDefault(); quandFerme(); }} onMouseDown={({ target, currentTarget, detail }) => { if (target === currentTarget && !gardee && detail < 2) quandFerme(); }}>
			<div>
				<header><h2 id={id} className="coupe">{fr(titre)}</h2><BoutonIcone icone={X} nom={FERMER} onClick={quandFerme} /></header>
				<div className="defile corps-feuille">{children}</div>
				{actions && <footer>{actions}</footer>}
			</div>
		</dialog>
	);
}
