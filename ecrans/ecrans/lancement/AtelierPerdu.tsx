// Le dossier de Régie n'est plus à sa place : on le dit, on n'en crée pas un autre par-dessus.
import { TriangleAlert } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import { DESIGNER, PERDU, PERDU_AIDE } from '../../textes/lancement.ts';

export function AtelierPerdu({ lieu, reessayer }: { lieu: string; reessayer: () => void }) {
	const plateforme = usePlateforme();
	const { agir, enCours } = useAction();
	const [erreur, setErreur] = useState<string | null>(null);
	const designer = async () => {
		setErreur(null);
		try {
			const choisi = await plateforme.choisirDossier();
			if (choisi !== null) await agir({ type: 'retrouver_atelier', lieu: choisi });
		} catch (cause) {
			setErreur(enErreur(cause).message);
		}
	};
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
