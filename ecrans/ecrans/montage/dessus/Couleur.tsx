// Une couleur de la vidéo : quelques pastilles, et son code pour toute autre.
import { useState } from 'react';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/montageDessus.ts';
import { Champ } from '../../../composants/Champ.tsx';
import './dessus.css';

const CODE_JUSTE = /^#[0-9a-f]{6}$/i;

type Props = { nom: string; valeur: string; quand: (couleur: string) => void };

export function Couleur({ nom, valeur, quand }: Props) {
	const [tape, noter] = useState<string | null>(null);
	const finir = () => {
		if (tape !== null && CODE_JUSTE.test(tape.trim())) quand(tape.trim().toLowerCase());
		noter(null);
	};
	return (
		<div className="couleur-video" role="group" aria-label={fr(nom)}>
			<div className="pastilles">
				<span className="discret">{fr(nom)}</span>
				{Object.entries(T.PASTILLES).map(([couleur, dite]) => (
					<button key={couleur} type="button" aria-label={fr(T.couleurDe(fr(nom), fr(dite)))} aria-pressed={valeur.toLowerCase() === couleur} style={{ background: couleur }} onClick={() => quand(couleur)} />
				))}
			</div>
			<Champ nom={T.CODE} valeur={tape ?? valeur} max={7} quand={noter} quandQuitte={finir} auClavier={(evenement) => { if (evenement.key === 'Enter') { evenement.preventDefault(); finir(); } }} />
		</div>
	);
}
