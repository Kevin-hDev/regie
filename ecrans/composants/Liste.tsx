import { Check } from 'lucide-react';
import { useEffect, useLayoutEffect, useRef, type KeyboardEvent, type MouseEvent, type PointerEvent, type ReactNode } from 'react';
import { SUR_MAC } from '../plateforme/surMac.ts';
import { fr } from '../textes/francais.ts';
import { choisirDans } from './selection.ts';
import { useMorceaux } from './useMorceaux.ts';
import { useRangees } from './useRangees.ts';
import './case.css';
import './liste.css';

type Props<Element> = {
	nom: string; elements: Element[]; cle: (element: Element) => string; rendu: (element: Element) => ReactNode;
	choisi: string | null; quandChoisi: (cle: string) => void; quandOuvrir?: (cle: string) => void;
	/** grille : des affiches côte à côte ; sinon une ligne par élément. ouvrirAuClic : au doigt, il n'y a pas d'aperçu. */
	grille?: boolean; ouvrirAuClic?: boolean; signature?: string;
	/** Plusieurs choix à la fois : `choisi` est alors celui qui a le clavier. */
	selection?: ReadonlySet<string>; quandSelection?: (selection: Set<string>) => void;
	/** Une case par élément : cliquer regarde (`choisi`), cocher choisit (`selection`). discretes : elles se montrent au survol, ou dès qu'une est cochée. */
	cases?: 'toujours' | 'discretes';
	/** La liste défile elle-même et ne met dans la page que ce qui se voit : pour les milliers d'éléments. */
	defile?: boolean;
	quandPrendre?: (evenement: PointerEvent, cle: string) => void;
	/** Clic droit, ou la touche « menu » du clavier. */
	quandMenu?: (evenement: MouseEvent, cle: string) => void;
};

const surCase = (evenement: MouseEvent): boolean => (evenement.target as globalThis.Element).closest('[data-case]') !== null;

/** Une liste à choisir. Flèches, Début et Fin déplacent le choix, Entrée ouvre ; avec `selection`, comme dans le Finder ; avec `cases`, Espace coche. */
export function Liste<Element>({ nom, elements, cle, rendu, choisi, quandChoisi, quandOuvrir, grille = false, ouvrirAuClic = false, signature = '', selection, quandSelection, cases, defile = false, quandPrendre, quandMenu }: Props<Element>) {
	const zone = useRef<HTMLUListElement>(null);
	const auClavier = useRef(false);
	const dedans = useRef(false);
	const ancre = useRef<string | null>(null);
	const morceaux = useMorceaux(elements.length, signature);
	const rang = elements.findIndex((element) => cle(element) === choisi);
	const enVue = Math.max(rang, 0);
	const { colonnes: voies, haut, rangees } = useRangees(zone, { actif: defile, grille, total: elements.length, enVue });
	const { visibles, reste, fin, montrer } = morceaux;

	const donnerLeClavier = () => {
		const element = zone.current?.querySelector<HTMLElement>(`[data-rang="${enVue}"]`);
		element?.focus({ preventScroll: true });
		return element;
	};
	useEffect(() => {
		if (!auClavier.current) return;
		auClavier.current = false;
		donnerLeClavier()?.scrollIntoView({ block: 'nearest' });
	}, [enVue, visibles]);
	// L'élément qui tenait le clavier vient de partir, classé ou sorti de la vue : un autre le reprend, au lieu de le laisser retomber en haut de la page.
	useLayoutEffect(() => { if (dedans.current && document.activeElement === document.body) donnerLeClavier(); });

	const choisir = (identifiant: string, { ajouter = false, etendre = false, regarder = true, avecLaRegardee = false }) => {
		if (regarder) quandChoisi(identifiant);
		if (cases && !ajouter && !etendre) { ancre.current = identifiant; return; }
		if (selection === undefined || quandSelection === undefined) return;
		// Avec des cases, rien ne se décoche sans qu'on l'ait demandé.
		const depart = avecLaRegardee && selection.size === 0 && choisi !== null && choisi !== identifiant ? new Set([choisi]) : selection;
		const suite = choisirDans(elements.map(cle), depart, ancre.current ?? choisi, identifiant, { ajouter: ajouter || cases !== undefined, etendre });
		ancre.current = suite.ancre;
		quandSelection(suite.choix);
	};
	const colonnes = () => {
		if (!grille || zone.current === null) return 1;
		return defile ? voies : getComputedStyle(zone.current).gridTemplateColumns.split(' ').length;
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const commande = evenement.metaKey || evenement.ctrlKey;
		// Cocher donne le clavier à une ligne sans la regarder : on part de celle qui l'a vraiment.
		const depart = Number((evenement.target as globalThis.Element).closest('li')?.dataset.rang ?? enVue);
		if (evenement.key === 'Enter' && quandOuvrir && elements[depart] !== undefined) {
			evenement.preventDefault();
			return quandOuvrir(cle(elements[depart]));
		}
		if (cases && evenement.key === ' ' && elements[depart] !== undefined) {
			evenement.preventDefault();
			return choisir(cle(elements[depart]), { ajouter: true, regarder: false });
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
		const suivant = Math.max(0, Math.min(elements.length - 1, depart + deplacer));
		if (suivant === depart && selection?.size !== 0) return;
		auClavier.current = suivant !== enVue;
		if (suivant === enVue) donnerLeClavier();
		if (!defile) montrer(suivant + 1);
		choisir(cle(elements[suivant]), { etendre: evenement.shiftKey });
	};
	const clic = (evenement: MouseEvent, identifiant: string) => {
		// Sur Mac, Ctrl et clic ouvrent le menu.
		if (quandMenu && SUR_MAC && evenement.ctrlKey) return;
		const ajouter = evenement.metaKey || evenement.ctrlKey || surCase(evenement);
		const etendre = evenement.shiftKey;
		if (ouvrirAuClic && quandOuvrir && !ajouter && !etendre) return quandOuvrir(identifiant);
		choisir(identifiant, { ajouter, etendre, regarder: cases === undefined || !(ajouter || etendre), avecLaRegardee: cases !== undefined && !surCase(evenement) });
	};

	const ligne = (position: number, place?: { top: number; voie: number }) => {
		const element = elements[position];
		const identifiant = cle(element);
		const regarde = identifiant === choisi;
		const estChoisi = selection ? selection.has(identifiant) : regarde;
		return (
			<li key={identifiant} role="option" aria-selected={estChoisi} aria-current={(cases && regarde) || undefined} data-vif={(cases ? regarde && !ouvrirAuClic : estChoisi) || undefined} aria-setsize={defile ? elements.length : undefined} aria-posinset={defile ? position + 1 : undefined}
				data-rang={position} data-impair={position % 2 === 0 || undefined} tabIndex={position === enVue ? 0 : -1}
				style={place && ({ top: place.top, '--voie': place.voie, height: haut } as React.CSSProperties)}
				onClick={(evenement) => clic(evenement, identifiant)} onDoubleClick={quandOuvrir && ((evenement) => { if (!surCase(evenement)) quandOuvrir(identifiant); })}
				onContextMenu={quandMenu && ((evenement) => quandMenu(evenement, identifiant))}
				onPointerDown={quandPrendre && ((evenement) => quandPrendre(evenement, identifiant))}>
				{cases && <span className="case" data-case aria-hidden><i><Check className="icone petite" /></i></span>}
				{rendu(element)}
			</li>
		);
	};

	return (
		<>
			<ul ref={zone} role="listbox" aria-label={fr(nom)} aria-multiselectable={quandSelection ? true : undefined}
				className={`${grille ? 'grille' : 'liste'}${defile ? ' virtuelle defile' : ''}`} onKeyDown={surTouche}
				data-cases={cases} data-coches={(cases && selection!.size > 0) || undefined} onFocus={() => { dedans.current = true; }} onBlur={() => { dedans.current = false; }}
				style={defile ? ({ '--voies': voies, '--total': `${rangees.getTotalSize()}px` } as React.CSSProperties) : undefined}>
				{defile
					? rangees.getVirtualItems().map(({ index, start, lane }) => ligne(index, { top: start, voie: lane }))
					: elements.slice(0, Math.max(visibles, rang + 1)).map((_, position) => ligne(position))}
			</ul>
			{!defile && reste && <div key={visibles} ref={fin} aria-hidden className="fin-de-liste" />}
		</>
	);
}
