// Se connecter à Fewchat, ou voir la connexion : sur la page « Automations » et dans les réglages.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Bandeau } from '../../composants/Zone.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { FewchatVu } from '../../plateforme/contrat/FewchatVu.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/automations.ts';
import { REESSAYER } from '../../textes/etats.ts';
import { fr } from '../../textes/francais.ts';
import type { LectureFewchat } from './useFewchat.ts';
import './automations.css';

export function RefusFewchat({ lecture: { refus, enRoute, relire }, connecter }: { lecture: LectureFewchat; connecter: () => void }) {
	if (refus === null) return null;
	// Mot de passe refusé, connexion terminée ou perdue : relire n'y changerait rien.
	const aReconnecter = refus.code === 'demande_invalide' || refus.code === 'introuvable';
	return <Bandeau texte={refus.message} action={aReconnecter ? <Bouton onClick={connecter}>{T.FEWCHAT.reconnecter}</Bouton> : <Bouton enCours={enRoute} onClick={relire}>{REESSAYER}</Bouton>} />;
}

type Props = { fewchat: FewchatVu; lecture: LectureFewchat; connecter: () => void; titre?: 'h2' | 'h3' };

export function ConnexionFewchat({ fewchat: { possible, adresse, connexion, lu_le: lu }, lecture: { enRoute, relire }, connecter, titre: Titre = 'h2' }: Props) {
	const maintenant = useMaintenant();
	const dire = useAvis();
	const { agir, enCours } = useAction();
	const fin = connexion?.type === 'instagram' ? connexion.jusqu_au : null;
	const finie = fin !== null && new Date(fin) <= new Date(maintenant);
	const deconnecter = () => void agir({ type: 'oublier_fewchat' }).then(() => dire(T.FEWCHAT.deconnectee), (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	if (!possible) return null;
	if (adresse === null) {
		return (
			<section>
				<Titre>{fr(T.FEWCHAT.titre)}</Titre>
				<p>{fr(T.FEWCHAT.texte)}</p>
				<div><Bouton enCours={enRoute} onClick={connecter}>{T.FEWCHAT.connecter}</Bouton></div>
				<p className="discret petit" role="status">{fr(enRoute ? T.FEWCHAT.lecture : T.FEWCHAT.range)}</p>
			</section>
		);
	}
	return (
		<section>
			<Titre>{fr(finie ? T.FEWCHAT.terminee : T.FEWCHAT.connecte)}</Titre>
			<p className="adresse">{adresse}</p>
			{fin !== null && <p>{fr(T.jusquAu(fin, finie))}</p>}
			<p>{fr(lu === null ? T.FEWCHAT.jamaisLu : T.luLe(lu, maintenant))}</p>
			<div>
				{!finie && <Bouton enCours={enRoute} onClick={relire}>{T.FEWCHAT.lire}</Bouton>}
				<Bouton onClick={connecter}>{T.FEWCHAT.changer}</Bouton>
				<Bouton enCours={enCours} onClick={deconnecter}>{T.FEWCHAT.deconnecter}</Bouton>
			</div>
			<p className="discret petit">{fr(T.FEWCHAT.deconnexion)}</p>
		</section>
	);
}
