// Ce qu'il faut recopier sous la vidéo : la phrase de Régie, ou celle de la personne.
import { useId, useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Copier } from '../../composants/Copier.tsx';
import type { ElementDetail } from '../../plateforme/contrat/ElementDetail.ts';
import { LICENCES } from '../../plateforme/contrat/licences.ts';
import * as T from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { ChampSurPlace } from './ChampSurPlace.tsx';
import { useGeste } from './geste.ts';

export function Credit({ detail: { element, credit } }: { detail: ElementDetail }) {
	const id = useId();
	const [ouvert, setOuvert] = useState(false);
	const { modifier, enCours } = useGeste(element.id);
	const citer = LICENCES.find(({ licence }) => licence === element.licence?.licence)?.citer;
	return (
		<section aria-labelledby={id}>
			<h3 id={id}>{fr(T.CREDIT)}</h3>
			<ChampSurPlace element={element.id} champ="credit" valeur={element.credit || (credit ?? '')} lignes={4} ouvert={ouvert} quand={setOuvert}>
				{credit === null ? <p className="discret">{fr(citer === undefined ? T.NON_NOTE : T.SANS_CREDIT[citer])}</p> : <p className="texte-libre">{credit}</p>}
			</ChampSurPlace>
			{ouvert && <p className="discret petit">{fr(T.AIDE_CREDIT)}</p>}
			{!ouvert && credit !== null && (
				<div className="gestes">
					<Copier texte={credit} quoi={T.LE_CREDIT} />
					{element.credit !== '' && <Bouton genre="lien" enCours={enCours} onClick={() => void modifier({ type: 'credit', texte: '' })}>{T.REVENIR_CREDIT}</Bouton>}
				</div>
			)}
		</section>
	);
}
