// Se connecter à Metricool, ou voir la connexion : dans sa fenêtre et dans les réglages.
import { Bouton } from '../../composants/Bouton.tsx';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { MetricoolVu } from '../../plateforme/contrat/MetricoolVu.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/metricool.ts';
import { aReconnecter, type LectureMetricool } from './useMetricool.ts';
import './metricool.css';

type Niveau = 'h2' | 'h3';

/** Pendant que le navigateur attend la réponse de l'utilisateur. */
const EnAttente = ({ renoncer }: { renoncer: () => void }) => (
	<>
		<p role="status">{fr(T.RELIE.enCours)}</p>
		<div><Bouton onClick={renoncer}>{RENONCER}</Bouton></div>
	</>
);

export function Connecter({ metricool: { enConnexion, connecter, renoncer, refus }, titre: Titre = 'h2' }: { metricool: LectureMetricool; titre?: Niveau }) {
	return (
		<section>
			<Titre>{fr(T.CONNECTER)}</Titre>
			<p>{fr(T.RELIE.texte)}</p>
			{refus !== null && <p className="souci" role="alert">{fr(refus.message)}</p>}
			{enConnexion ? <EnAttente renoncer={renoncer} /> : <div><Bouton onClick={connecter}>{T.RELIE.bouton}</Bouton></div>}
			<p className="discret petit">{fr(T.RELIE.range)}</p>
		</section>
	);
}

export function Connecte({ metricool: { enConnexion, enLecture, connecter, renoncer, deconnecter, lire, refus }, vu, titre: Titre = 'h2' }: { metricool: LectureMetricool; vu: MetricoolVu; titre?: Niveau }) {
	const maintenant = useMaintenant();
	return (
		<section className="relie">
			<Titre>{fr(aReconnecter(refus) ? T.RELIE.terminee : T.RELIE.connecte)}</Titre>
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
