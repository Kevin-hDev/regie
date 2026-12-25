import { useEffect, useRef, type KeyboardEvent, type MouseEvent, type PointerEvent, type ReactNode } from 'react';
import { fr } from '../textes/francais.ts';
import { choisirDans } from './selection.ts';
import { useMorceaux } from './useMorceaux.ts';
import { useRangees } from './useRangees.ts';
import './liste.css';

type Props<Element> = {
	nom: string; elements: Element[]; cle: (element: Element) => string; rendu: (element: Element, choisi: boolean) => ReactNode;
	choisi: string | null; quandChoisi: (cle: string) => void; quandOuvrir?: (cle: string) => void;
	/** grille : des affiches côte à côte ; sinon une ligne par élément. ouvrirAuClic : au doigt, il n'y a pas d'aperçu. */
	grille?: boolean; ouvrirAuClic?: boolean; signature?: string;
	/** Plusieurs choix à la fois : `choisi` est alors celui qui a le clavier. */
	selection?: ReadonlySet<string>; quandSelection?: (selection: Set<string>) => void;
	/** La liste défile elle-même et ne met dans la page que ce qui se voit : pour les milliers d'éléments. */
	defile?: boolean;
	quandPrendre?: (evenement: PointerEvent, cle: string) => void;
};

/** Une liste à choisir. Flèches, Début et Fin déplacent le choix, Entrée ouvre ; avec `selection`, comme dans le Finder. */
export function Liste<Element>({ nom, elements, cle, rendu, choisi, quandChoisi, quandOuvrir, grille = false, ouvrirAuClic = false, signature = '', selection, quandSelection, defile = false, quandPrendre }: Props<Element>) {
	const zone = useRef<HTMLUListElement>(null);
	const auClavier = useRef(false);
	const ancre = useRef<string | null>(null);
	const morceaux = useMorceaux(elements.length, signature);
	const rang = elements.findIndex((element) => cle(element) === choisi);
	const enVue = Math.max(rang, 0);
	const { colonnes: voies, haut, rangees } = useRangees(zone, { actif: defile, grille, total: elements.length, enVue });
	const { visibles, reste, fin, montrer } = morceaux;

	useEffect(() => {
		if (!auClavier.current) return;
		auClavier.current = false;
		const element = zone.current?.querySelector<HTMLElement>(`[data-rang="${enVue}"]`);
		element?.focus({ preventScroll: true });
		element?.scrollIntoView({ block: 'nearest' });
	}, [enVue, visibles]);

	const choisir = (identifiant: string, ajouter = false, etendre = false) => {
		quandChoisi(identifiant);
		if (selection === undefined || quandSelection === undefined) return;
		const suite = choisirDans(elements.map(cle), selection, ancre.current ?? choisi, identifiant, { ajouter, etendre });
		ancre.current = suite.ancre;
		quandSelection(suite.choix);
	};
	const colonnes = () => {
		if (!grille || zone.current === null) return 1;
		return defile ? voies : getComputedStyle(zone.current).gridTemplateColumns.split(' ').length;
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const commande = evenement.metaKey || evenement.ctrlKey;
		if (evenement.key === 'Enter' && quandOuvrir && elements[enVue] !== undefined) {
			evenement.preventDefault();
			return quandOuvrir(cle(elements[enVue]));
		}
		if (quandSelection && commande && evenement.key.toLowerCase() === 'a') {
			evenement.preventDefault();
			return quandSelection(new Set(elements.map(cle)));
		}
		if (quandSelection && selection!.size > 0 && evenement.key === 'Escape') {
			evenement.preventDefault();
			return quandSelection(new Set());
		}
		const deplacer = { ArrowDown: colonnes(), ArrowUp: -colonnes(), ArrowRight: grille ? 1 : undefined, ArrowLeft: grille ? -1 : undefined, Home: -elements.length, End: elements.length }[evenement.key];
		if (deplacer === undefined || commande || evenement.altKey) return;
		evenement.preventDefault();
		const suivant = Math.max(0, Math.min(elements.length - 1, enVue + deplacer));
		if (suivant === enVue && selection?.size !== 0) return;
		auClavier.current = suivant !== enVue;
		if (!defile) montrer(suivant + 1);
		choisir(cle(elements[suivant]), false, evenement.shiftKey);
	};
	const clic = (evenement: MouseEvent, identifiant: string) => {
		const ajouter = evenement.metaKey || evenement.ctrlKey;
		if (ouvrirAuClic && quandOuvrir && !ajouter && !evenement.shiftKey) return quandOuvrir(identifiant);
		choisir(identifiant, ajouter, evenement.shiftKey);
	};

	const ligne = (position: number, place?: { top: number; voie: number }) => {
		const element = elements[position];
		const identifiant = cle(element);
		const estChoisi = selection ? selection.has(identifiant) : identifiant === choisi;
		return (
			<li key={identifiant} role="option" aria-selected={estChoisi} aria-setsize={defile ? elements.length : undefined} aria-posinset={defile ? position + 1 : undefined}
				data-rang={position} data-impair={position % 2 === 0 || undefined} tabIndex={position === enVue ? 0 : -1}
				style={place && ({ top: place.top, '--voie': place.voie, height: haut } as React.CSSProperties)}
				onClick={(evenement) => clic(evenement, identifiant)} onDoubleClick={quandOuvrir && (() => quandOuvrir(identifiant))}
				onPointerDown={quandPrendre && ((evenement) => quandPrendre(evenement, identifiant))}>
				{rendu(element, estChoisi)}
			</li>
		);
	};

	return (
		<>
			<ul ref={zone} role="listbox" aria-label={fr(nom)} aria-multiselectable={quandSelection ? true : undefined}
				className={`${grille ? 'grille' : 'liste'}${defile ? ' virtuelle defile' : ''}`} onKeyDown={surTouche}
				style={defile ? ({ '--voies': voies, '--total': `${rangees.getTotalSize()}px` } as React.CSSProperties) : undefined}>
				{defile
					? rangees.getVirtualItems().map(({ index, start, lane }) => ligne(index, { top: start, voie: lane }))
					: elements.slice(0, visibles).map((_, position) => ligne(position))}
			</ul>
			{!defile && reste && <div key={visibles} ref={fin} aria-hidden className="fin-de-liste" />}
		</>
	);
}
