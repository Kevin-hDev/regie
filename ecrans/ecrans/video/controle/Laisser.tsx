// Laisser un point tel quel, avec sa raison si on veut la dire.
import { useState } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Champ } from '../../../composants/Champ.tsx';
import { Feuille } from '../../../composants/Feuille.tsx';
import { NOM_CARACTERES } from '../../../plateforme/contrat/bornes.ts';
import { RENONCER } from '../../../textes/composants.ts';
import * as T from '../../../textes/controle.ts';

type Props = { nom: string; enCours: boolean; fermer: () => void; valider: (raison: string | null) => Promise<boolean> };

export function Laisser({ nom, enCours, fermer, valider }: Props) {
	const [raison, setRaison] = useState('');
	// Pendant l'envoi, la fenêtre reste : un refus doit y retrouver le texte.
	const renoncer = () => { if (!enCours) fermer(); };
	const envoyer = async () => { if (await valider(raison.trim() || null)) fermer(); };
	return (
		<Feuille titre={T.laisser(nom)} quandFerme={renoncer} actions={<><Bouton onClick={renoncer}>{RENONCER}</Bouton><Bouton genre="fort" enCours={enCours} onClick={() => void envoyer()}>{T.LAISSER}</Bouton></>}>
			<Champ nom={T.RAISON} valeur={raison} quand={setRaison} lignes={3} max={NOM_CARACTERES} aide={T.RAISON_AIDE} fige={enCours} focus />
		</Feuille>
	);
}
