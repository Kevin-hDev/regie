// Une case à cocher aux couleurs de Régie. `bloquee` : lisible et atteignable au clavier, mais rien ne se coche.
import { Check } from 'lucide-react';
import { fr } from '../textes/francais.ts';
import './case.css';

export function Case({ nom, coche, bloquee = false, quand, decrite }: { nom: string; coche: boolean; bloquee?: boolean; quand: (coche: boolean) => void; decrite?: string }) {
	return (
		<button type="button" role="checkbox" className="case" aria-checked={coche} aria-disabled={bloquee || undefined} aria-label={fr(nom)} aria-describedby={decrite} onClick={() => { if (!bloquee) quand(!coche); }}>
			<i aria-hidden><Check className="icone petite" /></i>
		</button>
	);
}
