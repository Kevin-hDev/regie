// « Dupliquer » : la copie s'ouvre, et l'annuler la retire.
import { useAvis } from '../../composants/Avis.tsx';
import { aller, lienVideo } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { DUPLIQUEE } from '../../textes/dupliquer.ts';

export function useDupliquer(): (video: Id) => void {
	const dire = useAvis();
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	return (video) => {
		// Un second geste pendant la copie en ferait une deuxième.
		if (enCours) return;
		agir({ type: 'dupliquer_video', video }).then((copie) => {
			direAvecAnnuler(DUPLIQUEE, copie);
			aller(lienVideo(copie.video));
		}, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	};
}
