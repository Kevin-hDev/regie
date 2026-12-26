// Une case à cocher aux couleurs de Régie. `bloquee` : lisible et atteignable au clavier, mais rien ne se coche.
import { Check, Minus } from 'lucide-react';
import { fr } from '../textes/francais.ts';
import './case.css';

type Props = {
	nom: string; /** mixte : une partie seulement ; cliquer coche alors le reste. */ coche: boolean | 'mixte'; bloquee?: boolean; quand: (coche: boolean) => void; decrite?: string;
	/** Écrire le nom à droite de la case. */ nommee?: boolean;
};

export function Case({ nom, coche, bloquee = false, quand, decrite, nommee = false }: Props) {
	const Marque = coche === 'mixte' ? Minus : Check;
	return (
		<button type="button" role="checkbox" className={nommee ? 'case nommee' : 'case'} aria-checked={coche === 'mixte' ? 'mixed' : coche} aria-disabled={bloquee || undefined} aria-label={fr(nom)} aria-describedby={decrite} onClick={() => { if (!bloquee) quand(coche !== true); }}>
			<i aria-hidden><Marque className="icone petite" /></i>{nommee && fr(nom)}
		</button>
	);
}
