// La place laissée à ce que Régie sait refaire.
import { Zone } from '../../composants/Zone.tsx';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/habitudes.ts';
import { ChoixReglage } from './ChoixReglage.tsx';
import { usePreferences } from './usePreferences.ts';

export function PlaceDisque() {
	const { vues, etat, reessayer, changer } = usePreferences();
	return (
		<section aria-label={T.PLACE}>
			<h2>{T.PLACE}</h2>
			<p>{fr(T.PLACE_AIDE)}</p>
			<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
				{vues && <ChoixReglage nom={T.PLACE_MAXIMALE} valeur={vues.preferences.cache_go} choix={T.PLACES} autre={T.gigas} quand={(valeur) => changer({ nom: 'cache_go', valeur })} />}
			</Zone>
		</section>
	);
}
