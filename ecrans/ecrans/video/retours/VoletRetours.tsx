import { MessageSquarePlus } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Message } from '../../../composants/Zone.tsx';
import * as T from '../../../textes/retours.ts';
import { horloge } from '../../../textes/temps.ts';
import { Saisie } from './Saisie.tsx';
import { UnRetour } from './UnRetour.tsx';
import type { Retours } from './useRetours.ts';

export function VoletRetours({ retours, image }: { retours: Retours; image: boolean }) {
	const commence = retours.brouillon?.texte.trim() ? retours.brouillon : null;
	return (
		<div className="volet-retours">
			{retours.ouverte
				? <Saisie retours={retours} image={image} />
				: <Bouton icone={MessageSquarePlus} className="ecrire" onClick={retours.ecrire}>{commence ? T.reprendreLeRetour(horloge(commence.instantS, { dixieme: true })) : T.ECRIRE}</Bouton>}
			{retours.liste.length === 0
				? !retours.ouverte && <Message texte={T.AUCUN} />
				: <ul>{retours.liste.map((retour) => <UnRetour key={retour.id} retour={retour} retours={retours} />)}</ul>}
		</div>
	);
}
