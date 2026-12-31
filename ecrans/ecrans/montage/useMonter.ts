// L'entrée d'une vidéo vers son montage : il se crée au premier « Monter », et s'ouvre ensuite.
import { useAvis } from '../../composants/Avis.tsx';
import { aller, lienMontage } from '../../coquille/route.ts';
import { estDansMontages } from '../../donnees/etapes.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { VideoVue } from '../../plateforme/contrat/VideoVue.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { MONTAGE_CREE, REMISE_DANS_MONTAGES } from '../../textes/montage.ts';

export function useMonter() {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const monter = async (video: VideoVue) => {
		const { id, montage } = video;
		if (!estDansMontages(video)) {
			try {
				const { action } = await agir({ type: 'monter', video: id });
				if (action !== null) direAvecAnnuler(montage ? REMISE_DANS_MONTAGES : MONTAGE_CREE, { action });
			} catch (cause) {
				return dire(enErreur(cause).message, { erreur: true });
			}
		}
		aller(lienMontage(id));
	};
	return { monter, enCours };
}
