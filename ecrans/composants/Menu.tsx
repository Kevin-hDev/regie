import { Check, ChevronDown, type LucideIcon } from 'lucide-react';
import { useId, useRef, useState, type CSSProperties, type KeyboardEvent } from 'react';
import { fr } from '../textes/francais.ts';
import { placer } from './flottant.ts';
import { Infobulle } from './Infobulle.tsx';
import './menu.css';

export type Entree = { cle: string; texte: string; coche?: boolean; faire: () => void };
export type Section = { titre?: string; entrees: Entree[]; unSeul?: boolean };
type Props = {
	nom: string; texte?: string; icone?: LucideIcon; sections: Section[]; actif?: boolean;
	/** Un bouton d'une autre allure, posé dans un dessin. */ classe?: string; style?: CSSProperties; /** Son nom au survol et au clavier. */ bulle?: boolean; /** En plus d'ouvrir le menu. */ auClic?: () => void;
};

/** Un bouton qui ouvre des choix. coche absente : une action ; présente : un choix, seul (unSeul) ou combinable. */
export function Menu({ nom, texte, icone: Icone, sections, actif = false, classe, style, bulle = false, auClic }: Props) {
	const id = useId();
	const bouton = useRef<HTMLButtonElement>(null);
	const couche = useRef<HTMLDivElement>(null);
	const [ouvert, setOuvert] = useState(false);
	const entrees = () => [...(couche.current?.querySelectorAll<HTMLButtonElement>('button') ?? [])];

	// Le navigateur dit « ouvert » une image trop tard : placé à ce moment-là, le menu apparaîtrait d'abord dans un coin.
	const avantBascule = ({ newState }: { newState: string }) => {
		if (newState === 'open') requestAnimationFrame(() => { if (couche.current && bouton.current) placer(couche.current, bouton.current); });
	};
	const surBascule = ({ newState }: { newState: string }) => {
		setOuvert(newState === 'open');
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
		if (!garder) { couche.current?.hidePopover(); bouton.current?.focus(); }
		faire();
	};
	const declencheur = (
		<button ref={bouton} type="button" className={classe ?? `bouton-menu ${texte ? '' : 'seul'}`} style={style} data-actif={actif || undefined} popoverTarget={id} aria-haspopup="menu" aria-expanded={ouvert} aria-label={fr(texte && texte !== nom ? `${nom} : ${texte}` : nom)} onClick={auClic}>
			{Icone && <Icone className="icone" aria-hidden />}
			{texte && <><span className="coupe">{fr(texte)}</span><ChevronDown className="icone petite" aria-hidden /></>}
		</button>
	);
	return (
		<>
			{bulle ? <Infobulle texte={nom}>{declencheur}</Infobulle> : declencheur}
			<div ref={couche} id={id} popover="auto" role="menu" aria-label={fr(nom)} className="menu defile" onBeforeToggle={avantBascule} onToggle={surBascule} onKeyDown={surTouche}>
				{sections.map(({ titre, entrees: choix, unSeul = false }, rang) => (
					<div key={titre ?? rang} role="group" aria-label={titre && fr(titre)}>
						{titre && <p aria-hidden>{fr(titre)}</p>}
						{choix.map((entree) => (
							<button key={entree.cle} type="button" tabIndex={-1} role={entree.coche === undefined ? 'menuitem' : unSeul ? 'menuitemradio' : 'menuitemcheckbox'} aria-checked={entree.coche} onClick={() => choisir(entree, entree.coche !== undefined && !unSeul)}>
								<Check className="icone petite" data-visible={entree.coche ?? false} aria-hidden /><span className="coupe">{fr(entree.texte)}</span>
							</button>
						))}
					</div>
				))}
			</div>
		</>
	);
}
