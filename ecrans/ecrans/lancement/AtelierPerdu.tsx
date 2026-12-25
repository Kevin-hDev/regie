// Le dossier de Régie n'est plus à sa place : on le dit, on n'en crée pas un autre par-dessus.
import { TriangleAlert } from 'lucide-react';
import { Bouton } from '../../composants/Bouton.tsx';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { DESIGNER, PERDU, PERDU_AIDE } from '../../textes/lancement.ts';
import { useDesigner } from './useDesigner.ts';

export function AtelierPerdu({ lieu, reessayer }: { lieu: string; reessayer: () => void }) {
	const { designer, enCours, erreur } = useDesigner((agir, lieu) => agir({ type: 'retrouver_atelier', lieu }));
	return (
		<div className="pas">
			<TriangleAlert className="icone" aria-hidden />
			<h1>{fr(PERDU)}</h1>
			<p className="chemin">{lieu}</p>
			<p className="discret">{fr(PERDU_AIDE)}</p>
			{erreur && <p className="erreur" role="alert">{fr(erreur)}</p>}
			<div className="pied">
				<Bouton enCours={enCours} onClick={designer}>{DESIGNER}</Bouton>
				<Bouton genre="fort" onClick={reessayer}>{REESSAYER}</Bouton>
			</div>
		</div>
	);
}
