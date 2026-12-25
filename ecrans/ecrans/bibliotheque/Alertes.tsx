import { TriangleAlert } from 'lucide-react';
import type { Alerte } from '../../plateforme/contrat/Alerte.ts';
import { fr } from '../../textes/francais.ts';
import { motsDe, parGravite } from './alertes.ts';

/** Toutes les alertes, expliquées, la plus grave d'abord. */
export function Alertes({ alertes }: { alertes: Alerte[] }) {
	if (alertes.length === 0) return null;
	return (
		<ul className="alertes">
			{parGravite(alertes).map((alerte) => {
				const { nom, phrase } = motsDe(alerte);
				return <li key={alerte.type}><TriangleAlert className="icone petite" aria-hidden /><p><b>{fr(nom)}.</b> {fr(phrase)}</p></li>;
			})}
		</ul>
	);
}
