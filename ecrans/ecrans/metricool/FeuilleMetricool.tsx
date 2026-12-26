// La fenêtre de Metricool : s'y connecter, le relire, et dire à quelles vidéos correspondent ses publications.
import { useRef, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { MetricoolVu } from '../../plateforme/contrat/MetricoolVu.ts';
import type { PublicationVue } from '../../plateforme/contrat/PublicationVue.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { ParTonIa } from '../facons/ParTonIa.tsx';
import { ChoisirVideo } from '../videos/ChoisirVideo.tsx';
import { ARelier } from './ARelier.tsx';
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

/** Pendant que le navigateur attend la réponse de l'utilisateur. */
const EnAttente = ({ renoncer }: { renoncer: () => void }) => (
	<>
		<p role="status">{fr(T.RELIE.enCours)}</p>
		<div><Bouton onClick={renoncer}>{RENONCER}</Bouton></div>
	</>
);

function Connecter({ metricool: { enConnexion, connecter, renoncer, refus } }: { metricool: LectureMetricool }) {
	return (
		<section>
			<h2>{fr(T.CONNECTER)}</h2>
			<p>{fr(T.RELIE.texte)}</p>
			{refus !== null && <p className="souci" role="alert">{fr(refus.message)}</p>}
			{enConnexion ? <EnAttente renoncer={renoncer} /> : <div><Bouton onClick={connecter}>{T.RELIE.bouton}</Bouton></div>}
			<p className="discret petit">{fr(T.RELIE.range)}</p>
		</section>
	);
}

function Connecte({ metricool: { enConnexion, enLecture, connecter, renoncer, deconnecter, lire, refus }, vu }: { metricool: LectureMetricool; vu: MetricoolVu }) {
	const maintenant = useMaintenant();
	return (
		<section className="relie">
			<h2>{fr(aReconnecter(refus) ? T.RELIE.terminee : T.RELIE.connecte)}</h2>
			<p role="status">{fr(enLecture ? T.RELIE.enLecture : vu.lu_le === null ? T.RELIE.jamaisLu : T.luLe(vu.lu_le, maintenant))}</p>
			{refus !== null && <p className="souci" role="alert">{fr(refus.message)}</p>}
			{enConnexion ? <EnAttente renoncer={renoncer} /> : (
				<div>
					{aReconnecter(refus) ? <Bouton onClick={connecter}>{T.RELIE.aNouveau}</Bouton> : <Bouton enCours={enLecture} onClick={lire}>{T.RELIE.lire}</Bouton>}
					<Bouton onClick={deconnecter}>{T.RELIE.deconnecter}</Bouton>
				</div>
			)}
			<p className="discret petit">{fr(T.RELIE.deconnexion)}</p>
		</section>
	);
}
