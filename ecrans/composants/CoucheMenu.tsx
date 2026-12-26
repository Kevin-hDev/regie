// Les choix d'un menu, dans une couche que rien ne coupe : celle d'un bouton (Menu) ou d'un clic droit (MenuContextuel).
import { Check } from 'lucide-react';
import type { KeyboardEvent, ReactNode, RefObject } from 'react';
import { fr } from '../textes/francais.ts';
import { placer, type Ancre } from './flottant.ts';
import './menu.css';

export type Entree = { cle: string; texte: string; /** Un logo, devant le texte. */ avant?: ReactNode; coche?: boolean; faire: () => void };
export type Section = { titre?: string; entrees: Entree[]; unSeul?: boolean };
type Props = { couche: RefObject<HTMLDivElement | null>; id?: string; nom: string; sections: Section[]; ancre: () => Ancre | null; quandBascule: (ouvert: boolean) => void; /** Le menu vient de se fermer sur ce choix. */ quandChoisi?: () => void };

export function CoucheMenu({ couche, id, nom, sections, ancre, quandBascule, quandChoisi }: Props) {
	const entrees = () => [...(couche.current?.querySelectorAll<HTMLButtonElement>('button') ?? [])];

	// Le navigateur dit « ouvert » une image trop tard : placé à ce moment-là, le menu apparaîtrait d'abord dans un coin.
	const avantBascule = ({ newState }: { newState: string }) => {
		if (newState === 'open') requestAnimationFrame(() => { const contre = ancre(); if (couche.current && contre) placer(couche.current, contre); });
	};
	const surBascule = ({ newState }: { newState: string }) => {
		quandBascule(newState === 'open');
		// Le navigateur l'annonce après coup : une touche a déjà pu choisir une ligne, qu'il ne faut pas lui reprendre.
		if (newState !== 'open' || couche.current === null || couche.current.contains(document.activeElement)) return;
		(couche.current.querySelector<HTMLButtonElement>('[aria-checked="true"]') ?? entrees()[0])?.focus();
	};
	const surTouche = (evenement: KeyboardEvent) => {
		const boutons = entrees();
		const rang = boutons.indexOf(document.activeElement as HTMLButtonElement);
		const suivant = { ArrowDown: rang + 1, ArrowUp: rang - 1, Home: 0, End: boutons.length - 1 }[evenement.key];
		if (evenement.key === 'Tab') couche.current?.hidePopover();
		if (suivant === undefined) return;
		evenement.preventDefault();
		boutons[(suivant + boutons.length) % boutons.length].focus();
	};
	const choisir = ({ faire }: Entree, garder: boolean) => {
		if (!garder) { couche.current?.hidePopover(); quandChoisi?.(); }
		faire();
	};
	return (
		<div ref={couche} id={id} popover="auto" role="menu" aria-label={fr(nom)} className="menu defile" onBeforeToggle={avantBascule} onToggle={surBascule} onKeyDown={surTouche}>
			{sections.map(({ titre, entrees: choix, unSeul = false }, rang) => (
				<div key={rang} role="group" aria-label={titre && fr(titre)}>
					{titre && <p className="coupe" aria-hidden>{fr(titre)}</p>}
					{choix.map((entree) => (
						<button key={entree.cle} type="button" tabIndex={-1} role={entree.coche === undefined ? 'menuitem' : unSeul ? 'menuitemradio' : 'menuitemcheckbox'} aria-checked={entree.coche} onClick={() => choisir(entree, entree.coche !== undefined && !unSeul)}>
							<Check className="icone petite" data-visible={entree.coche ?? false} aria-hidden /><span className="coupe">{entree.avant}{fr(entree.texte)}</span>
						</button>
					))}
				</div>
			))}
		</div>
	);
}
