// Les deux façons de remplir la liste, au choix de l'utilisateur : son IA, ou Régie qui lit Fewchat elle-même.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Copier } from '../../composants/Copier.tsx';
import { lien } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import type { FewchatVu } from '../../plateforme/contrat/FewchatVu.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/automations.ts';
import { fr } from '../../textes/francais.ts';
import type { LectureFewchat } from './useFewchat.ts';

export function DeuxFacons({ fewchat: { possible, adresse, connexion, lu_le: lu }, lecture: { enRoute, relire }, connecter }: { fewchat: FewchatVu; lecture: LectureFewchat; connecter: () => void }) {
	const maintenant = useMaintenant();
	const dire = useAvis();
	const { agir, enCours } = useAction();
	const fin = connexion?.type === 'instagram' ? connexion.jusqu_au : null;
	const finie = fin !== null && new Date(fin) <= new Date(maintenant);
	const deconnecter = () => void agir({ type: 'oublier_fewchat' }).then(() => dire(T.FEWCHAT.deconnectee), (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<div className="facons">
			<section>
				<h2>{fr(T.IA.titre)}</h2>
				<p>{fr(T.IA.texte)}</p>
				<div><Copier texte={T.IA.demande} nom={T.IA.copier} /></div>
				<p className="discret petit">{fr(T.IA.reliee)} <a href={lien('reglages')}>{T.IA.relier}</a></p>
			</section>
			{possible && adresse === null && (
				<section>
					<h2>{fr(T.FEWCHAT.titre)}</h2>
					<p>{fr(T.FEWCHAT.texte)}</p>
					<div><Bouton onClick={connecter}>{T.FEWCHAT.connecter}</Bouton></div>
					<p className="discret petit">{fr(T.FEWCHAT.range)}</p>
				</section>
			)}
			{possible && adresse !== null && (
				<section>
					<h2>{fr(finie ? T.FEWCHAT.terminee : T.FEWCHAT.connecte)}</h2>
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
			)}
		</div>
	);
}
