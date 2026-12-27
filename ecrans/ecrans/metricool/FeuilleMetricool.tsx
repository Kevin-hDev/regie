// La fenêtre de Metricool : s'y connecter, le relire, et dire à quelles vidéos correspondent ses publications.
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import type { MetricoolVu } from '../../plateforme/contrat/MetricoolVu.ts';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { ParTonIa } from '../facons/ParTonIa.tsx';
import { ChoisirVideo } from '../videos/ChoisirVideo.tsx';
import { ARelier } from './ARelier.tsx';
import { Connecte, Connecter } from './ConnexionMetricool.tsx';
import { PasParties } from './PasParties.tsx';
import { garder } from './Publication.tsx';
import { SansVideo } from './SansVideo.tsx';
import { aReconnecter, proposees, type LectureMetricool } from './useMetricool.ts';
import './metricool.css';

type Props = { metricool: LectureMetricool; vu: MetricoolVu; quandFerme: () => void };

export function FeuilleMetricool({ metricool, vu, quandFerme }: Props) {
	const [cherchee, setCherchee] = useState<{ une: PublicationVue; apres: () => void } | null>(null);
	const [ouvert, setOuvert] = useState(false);
	const mots = useRef('');
	const reconnues = proposees(vu);
	const sans = vu.a_relier.filter(({ video }) => video === null);
	const choisir = (une: PublicationVue, apres: () => void) => setCherchee({ une, apres });
	const revenir = () => { mots.current = ''; setCherchee(null); };
	return (<>
		<Feuille titre={T.METRICOOL} large quandFerme={quandFerme}>
			<div className="feuille-metricool">
				{vu.connecte ? (
					<>
						<Connecte metricool={metricool} vu={vu} />
						{reconnues.length > 0 && <ARelier publications={reconnues} metricool={metricool} choisir={choisir} />}
						{vu.pas_parties.length > 0 && <PasParties publications={vu.pas_parties} metricool={metricool} />}
						{sans.length > 0 && <SansVideo publications={sans} metricool={metricool} choisir={choisir} ouvert={ouvert} basculer={() => setOuvert(!ouvert)} />}
						{vu.lu_le !== null && vu.a_relier.length === 0 && !aReconnecter(metricool.refus) && <p className="discret">{fr(T.TOUT_EST_RELIE)}</p>}
						{vu.ecartees > 0 && <p className="de-cote discret petit">{fr(T.misesDeCote(vu.ecartees))} <Bouton genre="lien" onClick={({ currentTarget }) => { setOuvert(true); metricool.revoir(garder(currentTarget)); }}>{T.LES_REVOIR}</Bouton></p>}
					</>
				) : <div className="facons"><Connecter metricool={metricool} /><ParTonIa texte={T.IA.texte} demande={T.IA.demande} /></div>}
			</div>
		</Feuille>
		{cherchee !== null && <ChoisirVideo titre={T.CHOISIR} nom={T.VIDEOS} motsGardes={mots} quandChoisie={({ id }) => { metricool.relier({ [cherchee.une.publication]: id }, T.reliees(1), cherchee.apres); revenir(); }} quandFerme={revenir} />}
	</>);
}
