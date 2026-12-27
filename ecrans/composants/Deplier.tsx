import { ChevronRight } from 'lucide-react';
import type { ReactNode } from 'react';
import { fr } from '../textes/francais.ts';
import { Infobulle } from './Infobulle.tsx';
import './deplier.css';

/** Une ligne qui s'ouvre et se referme par son nom. `children` : ce qu'elle contient, dit sans l'ouvrir. */
export function Deplier({ nom, ouvert, quand, children }: { nom: string; ouvert: boolean; quand: (ouvert: boolean) => void; children?: ReactNode }) {
	return (
		<button type="button" className="deplier" aria-expanded={ouvert} onClick={() => quand(!ouvert)}>
			<ChevronRight className="icone petite" aria-hidden />
			<Infobulle texte={nom} siCoupe><b className="coupe">{fr(nom)}</b></Infobulle>
			{children && <span className="discret petit">{children}</span>}
		</button>
	);
}
