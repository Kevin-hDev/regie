import { useCallback } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import type { Id } from '../plateforme/contrat/Id.ts';
import { enErreur } from '../plateforme/plateforme.ts';
import { annule } from '../textes/coquille.ts';
import { useAction } from './useAction.ts';

/** `annuler(null)` défait la dernière action ; `direAvecAnnuler` dit ce qui vient d'être fait, avec son bouton « Annuler ». */
export function useAnnulation(): { annuler: (action: Id | null, ensuite?: () => void) => void; direAvecAnnuler: (texte: string, fait: { action: Id | null }) => void } {
	const dire = useAvis();
	const { agir } = useAction();
	const annuler = useCallback((action: Id | null, ensuite?: () => void) => {
		agir({ type: 'annuler', action }).then(({ quoi }) => { dire(annule(quoi)); ensuite?.(); }, (cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	}, [agir, dire]);
	const direAvecAnnuler = useCallback((texte: string, { action }: { action: Id | null }) => {
		dire(texte, action === null ? {} : { annuler: () => annuler(action) });
	}, [annuler, dire]);
	return { annuler, direAvecAnnuler };
}
