// Les dernières actions, et de quoi les reprendre.
import { Bouton } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Zone } from '../../composants/Zone.tsx';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { virgules } from '../../langue/ponctuation.ts';
import { ANNULER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { AUCUNE_ACTION, HISTORIQUE, PAR, annulerQuoi } from '../../textes/reglages.ts';
import { jourHeure } from '../../textes/temps.ts';

export function Historique() {
	const { donnees, etat, reessayer } = useLecture({ type: 'historique', video: null });
	const { annuler } = useAnnulation();
	return (
		<section aria-label={HISTORIQUE}>
			<h2>{HISTORIQUE}</h2>
			<Zone etat={etat} vide={donnees?.length === 0 || donnees === undefined} siVide={AUCUNE_ACTION} reessayer={reessayer}>
				<ul className="rangees">
					{donnees?.map((action) => (
						<li key={action.id}>
							<div className="nom">
								<span>{fr(action.quoi)}</span>
								<span className="discret petit">{virgules([jourHeure(action.le), PAR[action.par]])}</span>
							</div>
							{action.annulable && <Bouton aria-label={fr(annulerQuoi(action.quoi))} onClick={({ currentTarget }) => annuler(action.id, garderClavier(currentTarget, chezLesVoisines(currentTarget.closest('li')!, 'button')))}>{ANNULER}</Bouton>}
						</li>
					))}
				</ul>
			</Zone>
		</section>
	);
}
