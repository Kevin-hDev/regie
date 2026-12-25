// Ce que la personne dit d'un point. Un seul point part à la fois : rien à recalculer après une annulation.
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useRef } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { aSonTour } from '../../../donnees/envois.ts';
import { relireOuvertes } from '../../../donnees/relecture.ts';
import { useAction } from '../../../donnees/useAction.ts';
import { useAnnulation } from '../../../donnees/useAnnulation.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { PointControle } from '../../../plateforme/contrat/PointControle.ts';
import type { Sujet } from '../../../plateforme/contrat/Sujet.ts';
import type { Verdict } from '../../../plateforme/contrat/Verdict.ts';
import { enErreur } from '../../../plateforme/plateforme.ts';
import { JUGE, POINT_REPRIS } from '../../../textes/controle.ts';
import { cleSujet } from './points.ts';

/** verdict null : le point est repris. Rend vrai si c'est noté ; un refus se dit dans un avis. */
export type Juger = (sujet: Sujet, verdict: Verdict | null, raison?: string | null) => Promise<boolean>;

/** points : ceux que la personne a sous les yeux. Une réponse sur une version d'avant est refusée, et l'écran relit la nouvelle. */
export function useJuger(video: Id, points: PointControle[]): { juger: Juger; enCours: boolean } {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation(video);
	const dire = useAvis();
	const client = useQueryClient();
	const partis = useRef(new Set<string>());
	const juger = useCallback<Juger>(async (sujet, verdict, raison = null) => {
		const cle = cleSujet(sujet);
		if (partis.current.has(cle)) return false;
		partis.current.add(cle);
		const pour = points.find((point) => cleSujet(point.sujet) === cle)?.pour ?? null;
		try {
			direAvecAnnuler(verdict === null ? POINT_REPRIS : JUGE[verdict], await aSonTour(video, () => agir({ type: 'juger', video, sujet, verdict, pour, raison })));
			return true;
		} catch (cause) {
			const { code, message } = enErreur(cause);
			dire(message, { erreur: true });
			if (code === 'change_ailleurs') relireOuvertes(client);
			return false;
		} finally {
			partis.current.delete(cle);
		}
	}, [agir, direAvecAnnuler, dire, client, video, points]);
	return { juger, enCours };
}
