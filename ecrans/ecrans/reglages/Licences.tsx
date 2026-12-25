// Le texte de licence de chaque brique, lu à l'ouverture seulement : il pèse plus de 500 Ko.
import { Feuille } from '../../composants/Feuille.tsx';
import { Zone } from '../../composants/Zone.tsx';
import { useLicences } from '../../donnees/useLicences.ts';
import { LICENCES } from '../../textes/aPropos.ts';

export function Licences({ quandFerme }: { quandFerme: () => void }) {
	const { texte, etat, reessayer } = useLicences();
	return (
		<Feuille titre={LICENCES} quandFerme={quandFerme} large>
			<Zone etat={etat} vide={texte === undefined} siVide={null} reessayer={reessayer}>
				<pre className="licences" tabIndex={0} role="region" aria-label={LICENCES}>{texte}</pre>
			</Zone>
		</Feuille>
	);
}
