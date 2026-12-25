import type { LucideIcon } from 'lucide-react';
import type { KeyboardEvent } from 'react';
import { fr } from '../textes/francais.ts';
import { Infobulle } from './Infobulle.tsx';
import './capsule.css';

export type Choix<Valeur extends string> = { valeur: Valeur; texte: string; icone?: LucideIcon; compte?: number };
type Props<Valeur extends string> = {
	nom: string; choix: Choix<Valeur>[]; /** null : aucun de ces choix n'est celui en cours. */ valeur: Valeur | null; quand: (valeur: Valeur) => void;
	/** onglets : l'identifiant de la zone que ces choix changent. Sinon, un simple choix parmi plusieurs. */
	onglets?: string; pleine?: boolean;
};

/** Des choix côte à côte, un seul à la fois. Flèches pour passer de l'un à l'autre. */
export function Capsule<Valeur extends string>({ nom, choix, valeur, quand, onglets, pleine = false }: Props<Valeur>) {
	const surTouche = (evenement: KeyboardEvent<HTMLDivElement>) => {
		const pas = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[evenement.key];
		if (pas === undefined) return;
		evenement.preventDefault();
		const boutons = [...evenement.currentTarget.querySelectorAll('button')];
		const suivant = (boutons.indexOf(document.activeElement as HTMLButtonElement) + pas + choix.length) % choix.length;
		quand(choix[suivant].valeur);
		boutons[suivant].focus();
	};
	return (
		<div className={`capsule ${pleine ? 'pleine' : ''}`} role={onglets ? 'tablist' : 'radiogroup'} aria-label={fr(nom)} onKeyDown={surTouche}>
			{choix.map(({ valeur: possible, texte, icone: Icone, compte }, rang) => {
				const choisi = possible === valeur;
				const role = onglets ? { role: 'tab', 'aria-selected': choisi, 'aria-controls': onglets } : { role: 'radio', 'aria-checked': choisi };
				const bouton = (
					<button key={possible} type="button" {...role} data-choisi={choisi || undefined} tabIndex={choisi || (valeur === null && rang === 0) ? 0 : -1} aria-label={Icone && fr(texte)} onClick={() => quand(possible)}>
						{Icone ? <Icone className="icone" aria-hidden /> : <span className="coupe">{fr(texte)}</span>}
						{compte !== undefined && compte > 0 && <span className="compte">{compte}</span>}
					</button>
				);
				return Icone ? <Infobulle key={possible} texte={texte}>{bouton}</Infobulle> : bouton;
			})}
		</div>
	);
}
