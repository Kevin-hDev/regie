import { useCallback } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import type { Id } from '../plateforme/contrat/Id.ts';
import { enErreur } from '../plateforme/plateforme.ts';
import { annule } from '../textes/coquille.ts';
import { RIEN_A_ANNULER, RIEN_A_RETABLIR, retabli } from '../textes/historique.ts';
import { aAnnuler, aRetablir } from './annulation.ts';
import { aSonTour } from './envois.ts';
import { useAction } from './useAction.ts';

const SENS = {
	annuler: { viser: aAnnuler, rien: RIEN_A_ANNULER, dit: annule },
	retablir: { viser: aRetablir, rien: RIEN_A_RETABLIR, dit: retabli },
};

export type Annulation = {
	/** null : la dernière action de toutes. */
	annuler: (action: Id | null, ensuite?: () => void) => void;
	/** Refait une action annulée. */
	retablir: (action: Id) => void;
	/** Dit ce qui vient d'être fait, avec son bouton « Annuler ». Sans action, rien n'a changé : l'avis d'avant garde le sien. */
	direAvecAnnuler: (texte: string, fait: { action: Id | null }) => void;
	/** La dernière action de cette vidéo ; null : de toutes. */
	aller: (sens: keyof typeof SENS, video: Id | null) => void;
};

/** video : celle dont `annuler` et `direAvecAnnuler` défont les actions, à leur tour parmi ses envois. */
export function useAnnulation(video: Id | null = null): Annulation {
	const dire = useAvis();
	const { agir } = useAction();
	const direLErreur = useCallback((cause: unknown) => dire(enErreur(cause).message, { erreur: true }), [dire]);
	const annuler = useCallback((action: Id | null, ensuite?: () => void) => {
		aSonTour(video, () => agir({ type: 'annuler', action })).then(({ quoi }) => { dire(annule(quoi)); ensuite?.(); }, direLErreur);
	}, [agir, dire, direLErreur, video]);
	const retablir = useCallback((action: Id) => {
		aSonTour(video, () => agir({ type: 'retablir', action })).then(({ quoi }) => dire(retabli(quoi)), direLErreur);
	}, [agir, dire, direLErreur, video]);
	const direAvecAnnuler = useCallback((texte: string, { action }: { action: Id | null }) => {
		if (action !== null) dire(texte, { annuler: () => annuler(action) });
	}, [annuler, dire]);
	const aller = useCallback((sens: keyof typeof SENS, dans: Id | null) => {
		const { viser, rien, dit } = SENS[sens];
		const faire = async (action: Id | null) => { const { quoi } = await agir({ type: sens, action }); dire(dit(quoi)); };
		const dansLaVideo = async (id: Id) => {
			const visee = viser(await agir({ type: 'historique', video: id }));
			if (visee === undefined) dire(rien);
			else await faire(visee.id);
		};
		aSonTour(dans, () => (dans === null ? faire(null) : dansLaVideo(dans))).catch(direLErreur);
	}, [agir, dire, direLErreur]);
	return { annuler, retablir, direAvecAnnuler, aller };
}
