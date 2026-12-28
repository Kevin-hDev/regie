// La porte des IA : l'interrupteur, et de quoi brancher une IA. Ce qu'elle a le droit de faire : `DroitsIa`.
import { useQueryClient } from '@tanstack/react-query';
import { useAvis } from '../../composants/Avis.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { useMaintenant } from '../../donnees/useMaintenant.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/porteIa.ts';
import { cleJour, heure, jourHeure } from '../../textes/temps.ts';
import { ACopier } from './ACopier.tsx';
import { ClaudeCode } from './ClaudeCode.tsx';

export function ConnecterIa() {
	const { donnees: vue, etat, reessayer } = useLecture({ type: 'porte_ia' });
	const { agir } = useAction();
	const client = useQueryClient();
	const dire = useAvis();
	const maintenant = useMaintenant();
	const basculer = (ouverte: boolean) => {
		agir({ type: 'ouvrir_porte_ia', ouverte }).then(
			(neuve) => client.setQueryData(cleDe({ type: 'porte_ia' }), neuve),
			// Fermer ferme même quand le réglage ne s'écrit pas : l'ancienne vue mentirait.
			(cause) => { dire(enErreur(cause).message, { erreur: true }); reessayer(); },
		);
	};
	const derniere = vue?.derniere_le;
	return (
		<section className="porte-ia" aria-label={T.CONNECTER_IA}>
			<h2>{T.CONNECTER_IA}</h2>
			<Zone etat={etat} vide={vue === undefined} siVide={null} reessayer={reessayer}>
				{vue && (
					<>
						<p>{fr(T.PHRASE)}</p>
						<Interrupteur nom={T.LAISSER} valeur={vue.ouverte} quand={basculer} />
						{vue.empechee !== null && <Bandeau texte={vue.empechee} />}
						{vue.branchement && (
							<>
								<ClaudeCode lignes={vue.branchement.commande} />
								<ACopier titre={T.POUR_AUTRE} aide={T.AIDE_AUTRE} texte={vue.branchement.reglage} quoi={T.LE_REGLAGE} />
								<p className="discret petit">
									{derniere ? T.derniereDemande(cleJour(derniere) === cleJour(maintenant) ? heure(derniere) : jourHeure(derniere)) : fr(T.AUCUNE_DEMANDE)} {fr(T.SE_REVEILLE)}
								</p>
							</>
						)}
					</>
				)}
			</Zone>
		</section>
	);
}
