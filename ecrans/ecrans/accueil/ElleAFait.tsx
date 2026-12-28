// Les derniers gestes de l'IA. Un lot n'a qu'une ligne : il se défait d'un geste.
import { Bouton } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Groupe } from '../../composants/Groupe.tsx';
import { lienReglages } from '../reglages/categories.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { ActionPassee } from '../../plateforme/contrat/ActionPassee.ts';
import { TOUT_VOIR } from '../../textes/accueil.ts';
import { ANNULER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { ELLE_A_FAIT } from '../../textes/questions.ts';
import { annulerQuoi } from '../../textes/reglages.ts';
import { jourHeure } from '../../textes/temps.ts';
import { faitParLIa } from './choix.ts';

const LIGNES = 5;

export function ElleAFait({ actions, maintenant }: { actions: ActionPassee[]; maintenant: number }) {
	const { annuler } = useAnnulation();
	const faites = faitParLIa(actions, maintenant).slice(0, LIGNES);
	if (faites.length === 0) return null;
	return (
		<Groupe nom={ELLE_A_FAIT} memoire="accueil-par-l-ia" action={<a className="tout-voir" href={lienReglages('version')}>{TOUT_VOIR}</a>}>
			<ul className="dernieres a-confirmer" aria-label={ELLE_A_FAIT}>
				{faites.map(({ id, quoi, le, annulable }) => (
					<li key={id}>
						<div className="question">
							<span>{fr(quoi)}</span>
							<span className="discret petit">{jourHeure(le)}</span>
						</div>
						{annulable && <Bouton aria-label={fr(annulerQuoi(quoi))} onClick={({ currentTarget }) => annuler(id, garderClavier(currentTarget, chezLesVoisines(currentTarget.closest('li') ?? currentTarget, 'button')))}>{ANNULER}</Bouton>}
					</li>
				))}
			</ul>
		</Groupe>
	);
}
