// Le premier jour de la semaine et le format de l'heure : la page se relit quand ils changent (langue/choisir.ts).
import { Zone } from '../../composants/Zone.tsx';
import * as T from '../../textes/habitudes.ts';
import { ChoixReglage } from './ChoixReglage.tsx';
import { usePreferences } from './usePreferences.ts';

export function SemaineHeure() {
	const { vues, etat, reessayer, changer } = usePreferences();
	return (
		<section aria-label={T.SEMAINE_ET_HEURE}>
			<h2>{T.SEMAINE_ET_HEURE}</h2>
			<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
				{vues && (
					<>
						<ChoixReglage nom={T.PREMIER_JOUR} valeur={vues.preferences.premier_jour} choix={T.JOURS} quand={(valeur) => changer({ nom: 'premier_jour', valeur })} />
						<ChoixReglage nom={T.FORMAT_HEURE} valeur={vues.preferences.format_heure} choix={T.FORMATS_HEURE} quand={(valeur) => changer({ nom: 'format_heure', valeur })} />
					</>
				)}
			</Zone>
		</section>
	);
}
