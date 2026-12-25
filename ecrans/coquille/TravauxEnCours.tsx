// En bas de la barre, les travaux qui tournent. Rien quand il n'y en a pas.
import { X } from 'lucide-react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { useAvis } from '../composants/Avis.tsx';
import { useAction } from '../donnees/useAction.ts';
import { useLecture } from '../donnees/useLecture.ts';
import type { Travail } from '../plateforme/contrat/Travail.ts';
import { enErreur } from '../plateforme/plateforme.ts';
import { EN_ATTENTE, GENRES, TRAVAUX, arreter } from '../textes/coquille.ts';
import { fr } from '../textes/francais.ts';

const tourne = ({ etat }: Travail) => etat.type === 'en_attente' || etat.type === 'en_cours';

export function TravauxEnCours() {
	const { donnees = [] } = useLecture({ type: 'travaux' });
	const { agir } = useAction();
	const dire = useAvis();
	const travaux = donnees.filter(tourne);
	if (travaux.length === 0) return null;
	return (
		<ul className="travaux" aria-label={TRAVAUX}>
			{travaux.map(({ id, genre, etat }) => (
				<li key={id}>
					<span className="coupe">{fr(GENRES[genre])}</span>
					<em>{fr(etat.type === 'en_cours' ? `${Math.round(etat.part * 100)} %` : EN_ATTENTE)}</em>
					<BoutonIcone icone={X} nom={arreter(GENRES[genre])} onClick={() => agir({ type: 'arreter_travail', travail: id }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }))} />
				</li>
			))}
		</ul>
	);
}
