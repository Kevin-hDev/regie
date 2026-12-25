// La pose de la musique : demandée après les gestes en route, suivie dans les travaux, arrêtée si on veut.
import { useEffect, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useLecture } from '../../../donnees/useLecture.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Travail } from '../../../plateforme/contrat/Travail.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { POSE_FINIE } from '../../../textes/musique.ts';

const tourne = ({ etat }: Travail) => etat.type === 'en_attente' || etat.type === 'en_cours';

export function usePose(video: Id) {
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const [lancee, setLancee] = useState<Travail | null>(null);
	const [erreur, setErreur] = useState<string | null>(null);
	const travaux = useLecture({ type: 'travaux' }).donnees ?? [];
	// Celle qui tourne se suit même lancée avant d'ouvrir l'écran ; une fois finie, seule celle d'ici a quelque chose à dire.
	const travail = travaux.find((un) => un.genre === 'poser_musique' && un.video === video && tourne(un)) ?? travaux.find(({ id }) => id === lancee?.id) ?? lancee;
	const finie = travail !== null && travail.id === lancee?.id && travail.etat.type === 'fini';
	useEffect(() => { if (finie) { setLancee(null); dire(POSE_FINIE); } }, [finie]);
	const dit = (cause: unknown) => setErreur(enErreur(cause).message);
	return {
		etat: travail?.etat ?? null, erreur, /** Elle attend, elle part ou elle tourne : une seconde ne se lance pas. */ enRoute: enCours || (travail !== null && tourne(travail)),
		poser: () => { setErreur(null); setLancee(null); aSonTour(video, () => agir({ type: 'poser_musique', video })).then(setLancee, dit); },
		arreter: () => { if (travail !== null) agir({ type: 'arreter_travail', travail: travail.id }).catch(dit); },
	};
}
export type PoseVideo = ReturnType<typeof usePose>;
