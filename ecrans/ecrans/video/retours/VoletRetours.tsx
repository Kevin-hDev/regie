import { MessageSquarePlus } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Message } from '../../../composants/Zone.tsx';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/retours.ts';
import { horloge } from '../../../textes/temps.ts';
import { Saisie } from './Saisie.tsx';
import { UnRetour } from './UnRetour.tsx';
import type { Retours } from './useRetours.ts';

type Props = { retours: Retours; /** Faux : pas de vidéo à regarder, donc rien à écrire pour l'instant. */ lisible: boolean; /** Un endroit de l'image peut se montrer. */ image: boolean };

export function VoletRetours({ retours, lisible, image }: Props) {
	const commence = retours.brouillon?.texte.trim() ? retours.brouillon : null;
	return (
		<div className="volet-retours">
			{retours.ouverte
				? <Saisie retours={retours} image={image} />
				: lisible
					? <Bouton icone={MessageSquarePlus} className="ecrire" onClick={retours.ecrire}>{commence ? T.reprendreLeRetour(horloge(commence.instantS, { dixieme: true })) : T.ECRIRE}</Bouton>
					: <p className="discret">{fr(T.SANS_VIDEO)}</p>}
			{retours.liste.length === 0
				? !retours.ouverte && lisible && <Message texte={T.AUCUN} />
				: <ul>{retours.liste.map((retour) => <UnRetour key={retour.id} retour={retour} retours={retours} />)}</ul>}
		</div>
	);
}
