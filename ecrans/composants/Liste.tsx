import { useEffect, useRef, type KeyboardEvent, type ReactNode } from 'react';
import { fr } from '../textes/francais.ts';
import { useMorceaux } from './useMorceaux.ts';
import './liste.css';

type Props<Element> = {
	nom: string; elements: Element[]; cle: (element: Element) => string; rendu: (element: Element, choisi: boolean) => ReactNode;
	choisi: string | null; quandChoisi: (cle: string) => void; quandOuvrir?: (cle: string) => void;
	/** grille : des affiches côte à côte ; sinon une ligne par élément. ouvrirAuClic : au doigt, il n'y a pas d'aperçu. */
	grille?: boolean; ouvrirAuClic?: boolean; signature?: string;
};

/** Une liste dont un élément est choisi. Flèches, Début et Fin déplacent le choix, Entrée ouvre. */
export function Liste<Element>({ nom, elements, cle, rendu, choisi, quandChoisi, quandOuvrir, grille = false, ouvrirAuClic = false, signature = '' }: Props<Element>) {
	const zone = useRef<HTMLUListElement>(null);
	const auClavier = useRef(false);
	const { visibles, reste, fin, montrer } = useMorceaux(elements.length, signature);
	const rang = elements.findIndex((element) => cle(element) === choisi);
	const enVue = Math.max(rang, 0);

	useEffect(() => {
		if (!auClavier.current) return;
		auClavier.current = false;
		const element = zone.current?.querySelector<HTMLElement>(`[data-rang="${enVue}"]`);
		element?.focus();
		element?.scrollIntoView({ block: 'nearest' });
	}, [enVue, visibles]);

	const colonnes = () => {
		if (!grille || zone.current === null) return 1;
		return getComputedStyle(zone.current).gridTemplateColumns.split(' ').length;
	};
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key === 'Enter' && quandOuvrir) {
			evenement.preventDefault();
			return quandOuvrir(cle(elements[enVue]));
		}
		const deplacer = { ArrowDown: colonnes(), ArrowUp: -colonnes(), ArrowRight: grille ? 1 : undefined, ArrowLeft: grille ? -1 : undefined, Home: -elements.length, End: elements.length }[evenement.key];
		if (deplacer === undefined || evenement.metaKey || evenement.ctrlKey || evenement.altKey) return;
		evenement.preventDefault();
		const suivant = Math.max(0, Math.min(elements.length - 1, enVue + deplacer));
		if (suivant === enVue) return;
		auClavier.current = true;
		montrer(suivant + 1);
		quandChoisi(cle(elements[suivant]));
	};

	return (
		<>
			<ul ref={zone} role="listbox" aria-label={fr(nom)} className={grille ? 'grille' : 'liste'} onKeyDown={surTouche}>
				{elements.slice(0, visibles).map((element, position) => {
					const identifiant = cle(element);
					const estChoisi = identifiant === choisi;
					return (
						<li key={identifiant} role="option" aria-selected={estChoisi} data-rang={position} tabIndex={position === enVue ? 0 : -1} onClick={() => (ouvrirAuClic && quandOuvrir ? quandOuvrir(identifiant) : quandChoisi(identifiant))} onDoubleClick={quandOuvrir && (() => quandOuvrir(identifiant))}>
							{rendu(element, estChoisi)}
						</li>
					);
				})}
			</ul>
			{reste && <div key={visibles} ref={fin} aria-hidden className="fin-de-liste" />}
		</>
	);
}
