// Les dernières actions, et de quoi les reprendre.
import { useRef } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { useRelais } from '../../composants/clavier.ts';
import { Zone } from '../../composants/Zone.tsx';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { virgules } from '../../langue/ponctuation.ts';
import { ANNULER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { RETABLIR } from '../../textes/historique.ts';
import { ANNULEE, AUCUNE_ACTION, HISTORIQUE, PAR, annulerQuoi, retablirQuoi } from '../../textes/reglages.ts';
import { jourHeure } from '../../textes/temps.ts';

export function Historique() {
	const { donnees, etat, reessayer } = useLecture({ type: 'historique', video: null });
	const { annuler, retablir } = useAnnulation();
	const zone = useRef<HTMLElement>(null);
	const relais = useRelais(zone);
	return (
		<section aria-label={HISTORIQUE} ref={zone} {...relais}>
			<h2>{HISTORIQUE}</h2>
			<Zone etat={etat} vide={donnees?.length === 0 || donnees === undefined} siVide={AUCUNE_ACTION} reessayer={reessayer}>
				<ul className="rangees">
					{donnees?.map((action) => (
						<li key={action.id}>
							<div className="nom">
								<span>{fr(action.quoi)}</span>
								<span className="discret petit">{virgules([jourHeure(action.le), PAR[action.par], ...(action.annulee ? [ANNULEE] : [])])}</span>
							</div>
							{action.annulable && <Bouton aria-label={fr((action.annulee ? retablirQuoi : annulerQuoi)(action.quoi))} onClick={() => (action.annulee ? retablir : annuler)(action.id)}>{action.annulee ? RETABLIR : ANNULER}</Bouton>}
						</li>
					))}
				</ul>
			</Zone>
		</section>
	);
}
