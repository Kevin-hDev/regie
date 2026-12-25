// Dire qu'une vidéo vient de cette idée, ou le défaire.
import { useAvis } from '../../composants/Avis.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import type { Idee } from '../../plateforme/contrat/Idee.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/idees.ts';
import { ChoisirVideo } from '../videos/ChoisirVideo.tsx';

/** `attacher` faux : la vidéo ne vient plus de cette idée. L'autre origine de la vidéo ne change pas. */
export function useRattacher({ id, note: { genre } }: Idee) {
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	return async (video: Id, attacher: boolean) => {
		try {
			// Relue : `rattacher` écrit les deux origines d'un coup.
			const { fiche } = await agir({ type: 'video', video });
			const origine = { idee: fiche.idee, accroche: fiche.accroche, [genre]: attacher ? id : null };
			const prise = attacher && fiche[genre] !== null && fiche[genre] !== id;
			direAvecAnnuler(attacher ? `${T.RATTACHEE[genre]}${prise ? ` ${T.ETAIT_RATTACHEE[genre]}` : ''}` : T.DETACHEE, await agir({ type: 'rattacher', video, ...origine }));
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
}

export function Rattacher({ idee, quandFerme }: { idee: Idee; quandFerme: () => void }) {
	const rattacher = useRattacher(idee);
	return <ChoisirVideo titre={T.RATTACHER} nom={T.VIDEOS} quandChoisie={({ id }) => { quandFerme(); void rattacher(id, true); }} quandFerme={quandFerme} />;
}
