// La porte des IA : l'interrupteur, ce qu'elle permet, et de quoi brancher une IA.
import { useQueryClient } from '@tanstack/react-query';
import { useAvis } from '../../composants/Avis.tsx';
import { Copier } from '../../composants/Copier.tsx';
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

function Droits({ titre, droits, note }: { titre: string; droits: string[]; note?: string }) {
	return (
		<div role="group" aria-label={titre}>
			<h3>{titre}</h3>
			<ul>{droits.map((droit) => <li key={droit}>{fr(droit)}</li>)}</ul>
			{note && <p className="discret petit">{fr(note)}</p>}
		</div>
	);
}

/** `texte` se copie au caractère près : il ne passe pas par `fr`. */
function ACopier({ titre, aide, texte, quoi }: { titre: string; aide: string; texte: string; quoi: string }) {
	return (
		<div role="group" aria-label={titre}>
			<h3>{titre}</h3>
			<p className="discret petit">{fr(aide)}</p>
			<pre className="a-copier">{texte}</pre>
			<div className="boutons"><Copier texte={texte} quoi={quoi} /></div>
		</div>
	);
}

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
						<div className="droits">
							<Droits titre={T.ELLE_PEUT} droits={T.PEUT} note={T.TES_NOTES_COMPRISES} />
							<Droits titre={T.ELLE_NE_PEUT_PAS} droits={T.NE_PEUT_PAS} />
						</div>
						{vue.empechee !== null && <Bandeau texte={vue.empechee} />}
						{vue.branchement && (
							<>
								<ACopier titre={T.POUR_CLAUDE} aide={T.AIDE_CLAUDE} texte={vue.branchement.commande} quoi={T.LA_LIGNE} />
								<ACopier titre={T.POUR_AUTRE} aide={T.AIDE_AUTRE} texte={vue.branchement.reglage} quoi={T.LE_REGLAGE} />
								<p className="discret petit">
									{derniere ? T.derniereDemande(cleJour(derniere) === cleJour(maintenant) ? heure(derniere) : jourHeure(derniere)) : fr(T.AUCUNE_DEMANDE)} {fr(T.RESTER_OUVERTE)}
								</p>
							</>
						)}
					</>
				)}
			</Zone>
		</section>
	);
}
