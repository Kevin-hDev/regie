// « Fait », avec ce qui a été fait.
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { RETOUR_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import * as T from '../../../textes/retours.ts';

export function Reponse({ fermer, valider }: { fermer: () => void; valider: (reponse: string | null) => void }) {
	const [texte, setTexte] = useState('');
	return (
		<Feuille titre={T.FAIT} quandFerme={fermer} actions={<><Bouton onClick={fermer}>{T.ANNULER_SAISIE}</Bouton><Bouton genre="fort" onClick={() => { valider(texte.trim() || null); fermer(); }}>{T.VALIDER}</Bouton></>}>
			<Champ nom={T.REPONSE} valeur={texte} quand={setTexte} lignes={3} max={RETOUR_CARACTERES} aide={T.REPONSE_AIDE} focus />
		</Feuille>
	);
}
