// L'adresse et le mot de passe de Fewchat. Le mot de passe ne reste nulle part dans la page : il part au moteur, puis au trousseau.
import { useRef, useState, type KeyboardEvent } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Champ } from '../../composants/Champ.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { tourne } from '../../donnees/relecture.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { LIEN_CARACTERES, NOM_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/automations.ts';
import { RENONCER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';

export function FeuilleFewchat({ adresse: connue, quandFerme }: { adresse: string; quandFerme: () => void }) {
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const travaux = useLecture({ type: 'travaux' }).donnees ?? [];
	const [adresse, setAdresse] = useState(connue);
	const [motDePasse, setMotDePasse] = useState('');
	const [erreur, setErreur] = useState<string | null>(null);
	const parti = useRef(false);
	const connecter = async () => {
		if (parti.current) return;
		if (adresse.trim() === '' || motDePasse === '') return setErreur(T.FEWCHAT.incomplet);
		parti.current = true;
		setErreur(null);
		try {
			const { liste } = await agir({ type: 'connecter_fewchat', adresse: adresse.trim(), mot_de_passe: motDePasse });
			dire(T.connectee(liste.filter(({ origine }) => origine.type === 'fewchat').length));
			quandFerme();
		} catch (cause) {
			setErreur(enErreur(cause).message);
		} finally {
			parti.current = false;
		}
	};
	const fermer = () => {
		const lectures = parti.current ? travaux.filter((un) => un.genre === 'automations' && tourne(un)) : [];
		for (const { id } of lectures) void agir({ type: 'arreter_travail', travail: id }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
		quandFerme();
	};
	const entree = (evenement: KeyboardEvent) => { if (evenement.key === 'Enter') { evenement.preventDefault(); void connecter(); } };
	return (
		<Feuille titre={T.FEWCHAT.titre} quandFerme={fermer} actions={<><Bouton onClick={fermer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void connecter()}>{T.FEWCHAT.connecter}</Bouton></>}>
			<div className="feuille-fewchat">
				<Champ nom={T.FEWCHAT.adresse} valeur={adresse} quand={(ecrite) => { setAdresse(ecrite); setErreur(null); }} max={LIEN_CARACTERES} exemple={T.FEWCHAT.adresseExemple} fige={enCours} auClavier={entree} focus={connue === ''} />
				<Champ nom={T.FEWCHAT.motDePasse} type="password" valeur={motDePasse} quand={(ecrit) => { setMotDePasse(ecrit); setErreur(null); }} max={NOM_CARACTERES} aide={T.FEWCHAT.motDePasseAide} fige={enCours} auClavier={entree} focus={connue !== ''} />
				{erreur !== null && <p className="souci" role="alert">{fr(erreur)}</p>}
				<p className="discret petit" role="status">{fr(enCours ? T.FEWCHAT.patience : T.FEWCHAT.range)}</p>
			</div>
		</Feuille>
	);
}
