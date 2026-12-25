// La feuille d'envoi au téléphone : le code, l'adresse, ce qui part, et le temps qui reste. La fermer ne ferme pas le lien.
import { useQueryClient } from '@tanstack/react-query';
import { LoaderCircle, TriangleAlert } from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Copier } from '../../composants/Copier.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { Message, Zone } from '../../composants/Zone.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { EnvoiVu } from '../../plateforme/contrat/EnvoiVu.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/envoi.ts';
import { fr } from '../../textes/francais.ts';
import { CodeScanner } from './CodeScanner.tsx';
import { fermerFeuille, useFeuilleEnvoi } from './demande.ts';
import { useEnvoyer } from './useEnvoyer.ts';
import './envoi.css';

/** Les secondes avant l'échéance, relues chaque seconde. */
function useReste(echeance: string): number {
	const calculer = () => Math.max(0, Math.round((Date.parse(echeance) - Date.now()) / 1000));
	const [reste, setReste] = useState(calculer);
	useEffect(() => {
		setReste(calculer());
		const minuteur = setInterval(() => setReste(calculer()), 1000);
		return () => clearInterval(minuteur);
	}, [echeance]);
	return reste;
}

function Depannage() {
	const [ouvert, setOuvert] = useState(false);
	return (
		<div className="depannage">
			<Bouton genre="lien" aria-expanded={ouvert} onClick={() => setOuvert(!ouvert)}>{T.DEPANNAGE}</Bouton>
			{ouvert && <ul className="discret petit">{T.PISTES.map((piste) => <li key={piste}>{fr(piste)}</li>)}</ul>}
		</div>
	);
}

function Lien({ vu, ferme, recommencer }: { vu: EnvoiVu; ferme: () => ReactNode; recommencer: ReactNode }) {
	const reste = useReste(vu.ferme_le);
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const [refus, setRefus] = useState<string | null>(null);
	const fermerLien = () => agir({ type: 'fermer_envoi' }).then(() => client.setQueryData(cleDe({ type: 'envoi' }), null), (cause: unknown) => setRefus(enErreur(cause).message));
	if (reste === 0) return ferme();
	if (!vu.joignable) return <Message icone={TriangleAlert} texte={T.WIFI_PERDU} action={recommencer} />;
	return (
		<>
			<CodeScanner code={vu.code} />
			<div className="adresse"><p className="texte-libre">{vu.adresse}</p><Copier texte={vu.adresse} quoi={T.ADRESSE} /></div>
			<div>
				<h3>{T.PART}</h3>
				<ul>{vu.fichiers.map((nom, rang) => <li key={`${rang} ${nom}`} className="coupe">{nom}</li>)}{vu.legende && <li>{T.LEGENDE}</li>}</ul>
			</div>
			<p className="discret">{T.fermeDans(reste)}</p>
			{vu.ouvert && <p role="status">{T.OUVERT}</p>}
			{refus !== null && <p className="souci" role="alert">{fr(refus)}</p>}
			<Bouton enCours={enCours} onClick={fermerLien}>{T.FERMER_LIEN}</Bouton>
			<p className="discret petit">{fr(T.PRUDENCE)}</p>
			<Depannage />
		</>
	);
}

function Contenu() {
	const { demande, enCours, erreur, remplace } = useFeuilleEnvoi();
	const envoyer = useEnvoyer();
	const lu = useLecture({ type: 'envoi' }, { actif: !enCours && erreur === null });
	const recommencer = demande && <Bouton genre="fort" onClick={() => envoyer(demande.fichiers, demande.legende_de)}>{T.RECOMMENCER}</Bouton>;
	const ferme = () => <Message texte={T.LIEN_FERME} action={recommencer} />;
	if (enCours) return <Message icone={LoaderCircle} tourne texte={T.PREPARATION} />;
	if (erreur !== null) return <Message icone={TriangleAlert} texte={erreur} action={recommencer} />;
	return (
		<>
			{remplace && <p className="discret">{T.REMPLACE}</p>}
			<Zone etat={lu.etat} vide={lu.donnees === undefined || lu.donnees === null} reessayer={lu.reessayer} siVide={ferme()}>
				{lu.donnees && <Lien key={lu.donnees.adresse} vu={lu.donnees} ferme={ferme} recommencer={recommencer} />}
			</Zone>
		</>
	);
}

/** Posée une fois pour toute l'appli. */
export function FeuilleEnvoi() {
	const { ouverte } = useFeuilleEnvoi();
	if (!ouverte) return null;
	return <Feuille titre={T.ENVOI} quandFerme={fermerFeuille}><Contenu /></Feuille>;
}
