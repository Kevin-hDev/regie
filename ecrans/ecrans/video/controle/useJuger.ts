// Ce que la personne dit d'un point. Un seul point part à la fois : rien à recalculer après une annulation.
import { useCallback, useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Sujet } from '../../../plateforme/contrat/Sujet.ts';
import type { Verdict } from '../../../plateforme/contrat/Verdict.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { JUGE, POINT_REPRIS } from '../../../textes/controle.ts';
import { cleSujet } from './points.ts';

/** verdict null : le point est repris. Rend vrai si c'est noté ; un refus se dit dans un avis. */
export type Juger = (sujet: Sujet, verdict: Verdict | null, raison?: string | null) => Promise<boolean>;

export function useJuger(video: Id): { juger: Juger; enCours: boolean } {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	const partis = useRef(new Set<string>());
	const juger = useCallback<Juger>(async (sujet, verdict, raison = null) => {
		const cle = cleSujet(sujet);
		if (partis.current.has(cle)) return false;
		partis.current.add(cle);
		try {
			direAvecAnnuler(verdict === null ? POINT_REPRIS : JUGE[verdict], await aSonTour(video, () => agir({ type: 'juger', video, sujet, verdict, raison })));
			return true;
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
			return false;
		} finally {
			partis.current.delete(cle);
		}
	}, [agir, direAvecAnnuler, dire, video]);
	return { juger, enCours };
}
