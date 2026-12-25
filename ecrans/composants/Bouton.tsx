import type { LucideIcon } from 'lucide-react';
import { LoaderCircle } from 'lucide-react';
import type { ButtonHTMLAttributes, ReactNode, Ref } from 'react';
import { fr } from '../textes/francais.ts';
import { Infobulle } from './Infobulle.tsx';
import './bouton.css';

type Commun = Omit<ButtonHTMLAttributes<HTMLButtonElement>, 'children' | 'type'> & { ref?: Ref<HTMLButtonElement>; icone?: LucideIcon; enCours?: boolean };
type Props = Commun & { genre?: 'normal' | 'fort' | 'lien'; children: ReactNode };

/** Le bouton de Régie. enCours : l'action tourne, un second appui ne la relance pas. */
export function Bouton({ genre = 'normal', icone: Icone, enCours = false, children, onClick, className = '', ...reste }: Props) {
	return (
		<button type="button" className={`bouton ${genre} ${className}`} aria-busy={enCours || undefined} aria-disabled={enCours || undefined} onClick={enCours ? undefined : onClick} {...reste}>
			{enCours ? <LoaderCircle className="icone petite tourne" aria-hidden /> : Icone && <Icone className="icone petite" aria-hidden />}
			<span className="coupe">{typeof children === 'string' ? fr(children) : children}</span>
		</button>
	);
}

/** Un bouton réduit à son icône : son nom se lit au survol, au clavier et par un lecteur d'écran. */
export function BoutonIcone({ icone: Icone, nom, touche, className = '', ...reste }: Commun & { icone: LucideIcon; nom: string; touche?: string }) {
	return (
		<Infobulle texte={touche === undefined ? nom : `${nom} (${touche})`}>
			<button type="button" className={`rond ${className}`} aria-label={fr(nom)} {...reste}><Icone className="icone" aria-hidden /></button>
		</Infobulle>
	);
}
