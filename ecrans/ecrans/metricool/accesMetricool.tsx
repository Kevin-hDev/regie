// Metricool dans une page : son bouton, ce qui attend l'utilisateur, et sa fenêtre.
import { Cable } from 'lucide-react';
import { useState } from 'react';
import { Bouton, BoutonIcone } from '../../composants/Bouton.tsx';
import { Bandeau } from '../../composants/Zone.tsx';
import { REESSAYER } from '../../textes/etats.ts';
import * as T from '../../textes/metricool.ts';
import { FeuilleMetricool } from './FeuilleMetricool.tsx';
import { useSuiviMetricool } from './SuiviMetricool.tsx';
import { aReconnecter, proposees } from './useMetricool.ts';

export function useAccesMetricool({ enIcone }: { enIcone: boolean }) {
	const metricool = useSuiviMetricool();
	const [ouverte, setOuverte] = useState(false);
	const ouvrir = () => setOuverte(true);
	const { vu, refus, lire, enLecture } = metricool;
	// Dans l'exemple, ou sans endroit sûr où garder la connexion : une porte qui ne s'ouvre pas ne se montre pas.
	if (vu === undefined || !vu.possible) return { bouton: null, bandeau: null, feuille: null, proposer: null };
	const attend = T.annonce(proposees(vu).length, vu.pas_parties.length);
	const regarder = <Bouton onClick={ouvrir}>{T.REGARDER}</Bouton>;
	return {
		bouton: enIcone ? <BoutonIcone icone={Cable} nom={T.METRICOOL} onClick={ouvrir} /> : <Bouton icone={Cable} onClick={ouvrir}>{T.METRICOOL}</Bouton>,
		bandeau: vu.connecte && !ouverte && (refus !== null
			? <Bandeau texte={refus.message} action={aReconnecter(refus) ? regarder : <Bouton enCours={enLecture} onClick={lire}>{REESSAYER}</Bouton>} />
			: attend !== '' && <Bandeau icone={vu.pas_parties.length > 0 ? undefined : Cable} texte={attend} action={regarder} />),
		feuille: ouverte && <FeuilleMetricool metricool={metricool} vu={vu} quandFerme={() => setOuverte(false)} />,
		/** Pour une page vide que Metricool remplirait. */
		proposer: vu.connecte ? null : <Bouton onClick={ouvrir}>{T.CONNECTER}</Bouton>,
	};
}
