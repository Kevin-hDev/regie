// Ce dont Régie prévient, et ce qui manque quand l'ordinateur ne la laisse pas faire.
import { BellOff, Bell } from 'lucide-react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Interrupteur } from '../../composants/Interrupteur.tsx';
import { Bandeau, Zone } from '../../composants/Zone.tsx';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/habitudes.ts';
import { usePreferences } from './usePreferences.ts';

export function Notifications() {
	const { vues, etat, reessayer, envoyer, changer, enCours } = usePreferences();
	if (vues && !vues.ordinateur) return null;
	const autorisation = vues?.ordinateur?.notifications;
	return (
		<section aria-label={T.NOTIFICATIONS}>
			<h2>{T.NOTIFICATIONS}</h2>
			<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
				{vues && (
					<>
						<p>{fr(T.NOTIFICATIONS_AIDE)}</p>
						{autorisation === 'a_demander' && <Bandeau icone={Bell} texte={T.PAS_DEMANDE} action={<Bouton enCours={enCours} onClick={() => envoyer('autorisation', { type: 'demander_notifications' })}>{T.AUTORISER}</Bouton>} />}
						{autorisation === 'refusees' && <Bandeau icone={BellOff} texte={T.REFUSEES} />}
						<div>
							{T.NOTIFIER.map(([nom, texte]) => <Interrupteur key={nom} nom={texte} valeur={vues.preferences[nom]} quand={(valeur) => changer({ nom, valeur })} />)}
						</div>
					</>
				)}
			</Zone>
		</section>
	);
}
