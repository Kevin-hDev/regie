// La langue qu'on parle d'habitude, et la longueur des lignes de sous-titres.
import { Zone } from '../../composants/Zone.tsx';
import type { Langue } from '../../plateforme/contrat/Langue.ts';
import * as T from '../../textes/habitudes.ts';
import { LANGUES } from '../../textes/paroles.ts';
import { ChoixReglage } from './ChoixReglage.tsx';
import { usePreferences } from './usePreferences.ts';

const PARLEES: [Langue | null, string][] = [[null, T.RECONNAITRE], ...(Object.entries(LANGUES) as [Langue, string][])];

export function HabitudesParoles() {
	const { vues, etat, reessayer, changer } = usePreferences();
	return (
		<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
			{vues && (
				<>
					<ChoixReglage nom={T.LANGUE_PARLEE} valeur={vues.preferences.langue_parlee} choix={PARLEES} quand={(valeur) => changer({ nom: 'langue_parlee', valeur })} />
					<ChoixReglage nom={T.LIGNES} valeur={vues.preferences.sous_titres_caracteres} choix={T.LONGUEURS} autre={T.caracteres} aide={T.LIGNES_AIDE} quand={(valeur) => changer({ nom: 'sous_titres_caracteres', valeur })} />
				</>
			)}
		</Zone>
	);
}
