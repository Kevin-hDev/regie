// La façon qui marche avec n'importe quel outil : une demande à copier, que l'IA de l'utilisateur sait suivre.
import { Copier } from '../../composants/Copier.tsx';
import { lienReglages } from '../reglages/categories.ts';
import * as T from '../../textes/facons.ts';
import { fr } from '../../textes/francais.ts';
import './facons.css';

export function ParTonIa({ texte, demande }: { texte: string; demande: string }) {
	return (
		<section>
			<h2>{fr(T.PAR_TON_IA)}</h2>
			<p>{fr(texte)}</p>
			<div><Copier texte={demande} nom={T.COPIER_LA_DEMANDE} /></div>
			<p className="discret petit">{fr(T.PAS_ENCORE_RELIEE)} <a href={lienReglages('connexions')}>{T.LA_RELIER}</a></p>
		</section>
	);
}
