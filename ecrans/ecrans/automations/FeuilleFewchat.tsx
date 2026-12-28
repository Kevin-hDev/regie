// L'adresse de Fewchat, puis au choix Instagram ou le mot de passe, comme sur la page de connexion de Fewchat.
import { Logo } from '../../composants/Logo.tsx';
import { useState, type KeyboardEvent } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { LIEN_CARACTERES, NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import * as T from '../../textes/automations.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { useConnexion } from './useConnexion.ts';

export function FeuilleFewchat({ adresse: connue, quandFerme }: { adresse: string; quandFerme: () => void }) {
	const { etape, erreur, setErreur, parInstagram, parMotDePasse, renoncer } = useConnexion(quandFerme);
	const [ecrite, setEcrite] = useState(connue);
	const [motDePasse, setMotDePasse] = useState('');
	const adresse = ecrite.trim();
	const enCours = etape !== null;
	const instagram = () => (adresse === '' ? setErreur(T.FEWCHAT.sansAdresse) : void parInstagram(adresse));
	const connecter = () => {
		if (enCours) return;
		if (adresse === '') return setErreur(T.FEWCHAT.sansAdresse);
		if (motDePasse === '') return setErreur(T.FEWCHAT.sansMotDePasse);
		void parMotDePasse(adresse, motDePasse);
	};
	const entree = (evenement: KeyboardEvent) => { if (evenement.key === 'Enter') { evenement.preventDefault(); connecter(); } };
	return (
		<Feuille titre={T.FEWCHAT.titre} quandFerme={etape === 'lecture' ? quandFerme : renoncer} gardee={etape === 'fenetre'} actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={etape === 'lecture'} aria-disabled={enCours || undefined} onClick={connecter}>{T.FEWCHAT.connecter}</Bouton></>}>
			<div className="feuille-fewchat">
				<Champ nom={T.FEWCHAT.adresse} valeur={ecrite} quand={(neuve) => { setEcrite(neuve); setErreur(null); }} max={LIEN_CARACTERES} exemple={T.FEWCHAT.adresseExemple} fige={enCours} focus={connue === ''} />
				<div className="par-instagram">
					<Bouton enCours={etape === 'fenetre'} aria-disabled={enCours || undefined} onClick={enCours ? undefined : instagram}><Logo de="instagram" />{fr(T.FEWCHAT.instagram)}</Bouton>
					<p className="discret petit">{fr(T.FEWCHAT.instagramAide)}</p>
				</div>
				<p className="ou"><span>{T.FEWCHAT.ou}</span></p>
				<Champ nom={T.FEWCHAT.motDePasse} type="password" valeur={motDePasse} quand={(neuf) => { setMotDePasse(neuf); setErreur(null); }} max={NOM_CARACTERES} aide={T.FEWCHAT.motDePasseAide} fige={enCours} auClavier={entree} />
				{erreur !== null && <p className="souci" role="alert">{fr(erreur)}</p>}
				<p className="discret petit" role="status">{fr(etape === null ? T.FEWCHAT.range : T.FEWCHAT[etape])}{etape === 'lecture' && <> {fr(T.FEWCHAT.fermable)}</>}</p>
			</div>
		</Feuille>
	);
}
