// Fewchat dans les réglages : les mêmes pièces que la page « Automations ».
import { Send } from 'lucide-react';
import { useState } from 'react';
import { Zone } from '../../composants/Zone.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import { ConnexionFewchat, RefusFewchat } from '../automations/ConnexionFewchat.tsx';
import { FeuilleFewchat } from '../automations/FeuilleFewchat.tsx';
import { useFewchat } from '../automations/useFewchat.ts';
import '../facons/facons.css';

export function ServiceFewchat() {
	const { donnees, etat, reessayer } = useLecture({ type: 'automations' });
	const fewchat = donnees?.fewchat;
	const lecture = useFewchat(fewchat);
	const [ouverte, setOuverte] = useState(false);
	if (fewchat && !fewchat.possible) return null;
	const connecter = () => setOuverte(true);
	return (
		<section aria-label="Fewchat">
			{/* Simple Icons n'a pas son logo : la même icône neutre que la page « Automations ». */}
			<h2><Send className="icone logo" aria-hidden />Fewchat</h2>
			<Zone etat={etat} vide={fewchat === undefined} siVide={null} reessayer={reessayer}>
				<RefusFewchat lecture={lecture} connecter={connecter} />
				{fewchat && <div className="facons"><ConnexionFewchat fewchat={fewchat} lecture={lecture} connecter={connecter} titre="h3" /></div>}
			</Zone>
			{ouverte && <FeuilleFewchat adresse={fewchat?.adresse ?? ''} quandFerme={() => setOuverte(false)} />}
		</section>
	);
}
