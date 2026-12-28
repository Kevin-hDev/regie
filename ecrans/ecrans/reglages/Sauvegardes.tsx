// Les copies des notes de Régie : en faire une, choisir combien en garder, revenir à l'une d'elles.
import { useQueryClient } from '@tanstack/react-query';
import { useRef, useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Deplier } from '../../composants/Deplier.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { SauvegardeVue } from '../../plateforme/contrat/SauvegardeVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/sauvegardes.ts';
import { jourHeure, poids } from '../../textes/temps.ts';
import { ChoixReglage } from './ChoixReglage.tsx';
import { usePreferences } from './usePreferences.ts';

function Copies() {
	const { donnees, etat, reessayer } = useLecture({ type: 'sauvegardes' });
	const { vues, changer } = usePreferences();
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const dire = useAvis();
	const [ouvert, setOuvert] = useState(false);
	const derniere = donnees?.sauvegardes[0];
	/** Un seul geste à la fois : deux clics rapides feraient deux copies, ou deux retours. */
	const enRoute = useRef(false);
	const seul = async (geste: () => Promise<void>) => {
		if (enRoute.current) return;
		enRoute.current = true;
		try {
			await geste();
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		} finally {
			enRoute.current = false;
		}
	};
	const sauvegarder = () => seul(async () => {
		client.setQueryData(cleDe({ type: 'sauvegardes' }), await agir({ type: 'sauvegarder' }));
		dire(T.FAITE);
	});
	const revenir = ({ nom, faite_le }: SauvegardeVue) => seul(async () => {
		await agir({ type: 'revenir_a_sauvegarde', nom });
		// Le moteur vient de copier l'état d'avant : c'est à lui que « Annuler » revient.
		const avant = (await agir({ type: 'sauvegardes' })).sauvegardes.find(({ motif }) => motif === 'retour');
		dire(T.revenue(faite_le), avant && { annuler: () => void seul(async () => { await agir({ type: 'revenir_a_sauvegarde', nom: avant.nom }); }) });
	});
	return (
		<Zone etat={etat} vide={donnees === undefined} siVide={null} reessayer={reessayer}>
			{donnees && (
				<>
					<p>{fr(derniere ? T.derniere(derniere.faite_le) : T.AUCUNE)}</p>
					<div className="boutons"><Bouton enCours={enCours} onClick={() => void sauvegarder()}>{T.SAUVEGARDER}</Bouton></div>
					{vues && <ChoixReglage nom={T.GARDEES} valeur={vues.preferences.sauvegardes_gardees} choix={T.NOMBRES} aide={T.GARDEES_AIDE} quand={(valeur) => changer({ nom: 'sauvegardes_gardees', valeur })} />}
					{derniere && (
						<div className="liste-etapes">
							<div className="liste-tete"><Deplier nom={T.toutes(donnees.sauvegardes.length)} ouvert={ouvert} quand={setOuvert} /></div>
							{ouvert && <ul className="rangees">
								{donnees.sauvegardes.map((une) => (
									<li key={une.nom}>
										<span className="nom"><b>{fr(jourHeure(une.faite_le))}</b><span className="discret petit">{T.MOTIFS[une.motif]}</span></span>
										<span className="discret petit">{poids(une.octets)}</span>
										<Bouton genre="lien" aria-label={fr(T.revenirA(une.faite_le))} onClick={() => void revenir(une)}>{T.REVENIR}</Bouton>
									</li>
								))}
							</ul>}
						</div>
					)}
					{derniere && <p className="chemin discret petit">{donnees.a_lieu}</p>}
				</>
			)}
		</Zone>
	);
}

export function Sauvegardes({ exemple, ratee }: { exemple: boolean; ratee: string | null }) {
	return (
		<section aria-label={T.SAUVEGARDES}>
			<h2>{T.SAUVEGARDES}</h2>
			<p>{fr(T.AIDE)}</p>
			{ratee !== null && <p className="erreur" role="alert">{fr(T.ratee(ratee))}</p>}
			{exemple ? <p>{fr(T.DANS_L_EXEMPLE)}</p> : <Copies />}
		</section>
	);
}
