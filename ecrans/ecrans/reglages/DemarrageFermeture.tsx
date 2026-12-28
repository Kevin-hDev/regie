// Quand Régie s'ouvre, et ce que fait la fermeture de sa fenêtre.
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/habitudes.ts';
import { usePreferences } from './usePreferences.ts';

export function DemarrageFermeture() {
	const { vues, etat, reessayer, envoyer, changer } = usePreferences();
	return (
		<section aria-label={T.DEMARRAGE}>
			<h2>{T.DEMARRAGE}</h2>
			<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
				{vues?.ordinateur && <Interrupteur nom={T.OUVRIR_AVEC} valeur={vues.ordinateur.au_demarrage} quand={(oui) => envoyer('au_demarrage', { type: 'ouvrir_au_demarrage', oui })} />}
				{vues && (
					<div>
						<Interrupteur nom={T.RESTER} valeur={vues.preferences.rester_ouverte} quand={(valeur) => changer({ nom: 'rester_ouverte', valeur })} />
						<p className="discret petit">{fr(T.RESTER_AIDE)}</p>
					</div>
				)}
			</Zone>
		</section>
	);
}
