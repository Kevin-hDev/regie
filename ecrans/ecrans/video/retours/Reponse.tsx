// « Fait », avec ce qui a été fait.
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { RETOUR_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import * as T from '../../../textes/retours.ts';

export function Reponse({ enCours, fermer, valider }: { enCours: boolean; fermer: () => void; valider: (reponse: string | null) => Promise<void> }) {
	const [texte, setTexte] = useState('');
	const [erreur, setErreur] = useState<string | null>(null);
	// Pendant l'envoi, la fenêtre reste : un refus doit y retrouver le texte.
	const renoncer = () => { if (!enCours) fermer(); };
	const envoyer = () => void valider(texte.trim() || null).then(fermer, (cause: unknown) => setErreur(enErreur(cause).message));
	return (
		<Feuille titre={T.FAIT} quandFerme={renoncer} actions={<><Bouton onClick={renoncer}>{T.ANNULER_SAISIE}</Bouton><Bouton genre="fort" enCours={enCours} onClick={envoyer}>{T.VALIDER}</Bouton></>}>
			<Champ nom={T.REPONSE} valeur={texte} quand={setTexte} lignes={3} max={RETOUR_CARACTERES} erreur={erreur} aide={T.REPONSE_AIDE} fige={enCours} focus />
		</Feuille>
	);
}
