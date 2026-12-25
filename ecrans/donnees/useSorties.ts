// Mettre au calendrier, déplacer, retirer, dire en ligne : un geste, un avis, et son « Annuler ».
import { useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Reseau } from '../plateforme/contrat/Reseau.ts';
import { enErreur } from '../plateforme/plateforme.ts';
import * as T from '../textes/sorties.ts';
import { aSonTour } from './envois.ts';
import { poserSorties } from './relecture.ts';
import { noterEnLigne, prevoir, type Liens } from './sorties.ts';
import { useAction } from './useAction.ts';
import { useAnnulation } from './useAnnulation.ts';

export function useSorties() {
	const client = useQueryClient();
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	/** Les vidéos dont un changement n'a pas encore sa réponse. */
	const [enRoute, setEnRoute] = useState<Id[]>([]);

	const suivre = async <Rendu>(video: Id, faire: () => Promise<Rendu>): Promise<Rendu> => {
		setEnRoute((avant) => [...avant, video]);
		try {
			return await faire();
		} finally {
			setEnRoute((avant) => avant.toSpliced(avant.indexOf(video), 1));
		}
	};

	/** `le` null : ces réseaux quittent le calendrier. Rend faux quand Régie refuse, et le dit. */
	const planifier = (video: Id, reseaux: Reseau[], le: string | null): Promise<boolean> => suivre(video, async () => {
		try {
			const fait = await aSonTour(video, () => agir({ type: 'planifier', video, reseaux, le }));
			poserSorties(client, video, (sorties) => prevoir(sorties, reseaux, le));
			direAvecAnnuler(le === null ? T.RETIREE : T.prevue(le, Date.now()), fait);
			return true;
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
			return false;
		}
	});

	/** `le` null : elle n'est pas en ligne sur ces réseaux. Rend faux quand Régie refuse, et le dit. */
	const constater = (video: Id, le: string | null, liens: Liens): Promise<boolean> => suivre(video, async () => {
		try {
			const fait = await aSonTour(video, () => agir({ type: 'constater', video, le, liens }));
			poserSorties(client, video, (sorties) => noterEnLigne(sorties, le, liens));
			direAvecAnnuler(le === null ? T.DEDITE : T.notee(Object.keys(liens) as Reseau[]), fait);
			return true;
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
			return false;
		}
	});

	return { planifier, constater, enRoute };
}
