// Metricool dans les réglages : les mêmes pièces que sa fenêtre.
import { Cable } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import * as T from '../../textes/metricool.ts';
import { Connecte, Connecter } from '../metricool/ConnexionMetricool.tsx';
import { FeuilleMetricool } from '../metricool/FeuilleMetricool.tsx';
import { useSuiviMetricool } from '../metricool/SuiviMetricool.tsx';
import { proposees } from '../metricool/useMetricool.ts';

export function ServiceMetricool() {
	const metricool = useSuiviMetricool();
	const { etat, reessayer } = useLecture({ type: 'metricool' });
	const [ouverte, setOuverte] = useState(false);
	const { vu } = metricool;
	// Dans l'exemple, ou sans endroit sûr où garder la connexion : une porte qui ne s'ouvre pas ne se montre pas.
	if (vu && !vu.possible) return null;
	const attend = vu?.connecte ? T.annonce(proposees(vu).length, vu.pas_parties.length) : '';
	return (
		<section aria-label={T.METRICOOL}>
			{/* Simple Icons n'a pas son logo : la même icône neutre que son bouton. */}
			<h2><Cable className="icone logo" aria-hidden />{T.METRICOOL}</h2>
			<Zone etat={etat} vide={vu === undefined} siVide={null} reessayer={reessayer}>
				{vu && <div className="feuille-metricool">{vu.connecte ? <Connecte metricool={metricool} vu={vu} titre="h3" /> : <Connecter metricool={metricool} titre="h3" />}</div>}
				{attend !== '' && <Bandeau icone={Cable} texte={attend} action={<Bouton onClick={() => setOuverte(true)}>{T.REGARDER}</Bouton>} />}
			</Zone>
			{ouverte && vu && <FeuilleMetricool metricool={metricool} vu={vu} quandFerme={() => setOuverte(false)} />}
		</section>
	);
}
