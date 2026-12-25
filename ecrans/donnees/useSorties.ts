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
import { noterEnLigne, prevoir } from './sorties.ts';
import { useAction } from './useAction.ts';
import { useAnnulation } from './useAnnulation.ts';

export type Constat = { reseau: Reseau; /** null : elle n'est pas en ligne. */ le: string | null; lien: string };

export function useSorties() {
	const client = useQueryClient();
	const { agir } = useAction();
	const { annuler } = useAnnulation();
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
	const direFait = (texte: string, actions: (Id | null)[]) => {
		const [derniere, ...avant] = actions.filter((action) => action !== null).reverse();
		// Un geste sur trois réseaux fait trois actions : un seul « Annuler » les défait, la dernière d'abord.
		const defaire = (action: Id, [suivante, ...reste]: Id[]): void => annuler(action, suivante === undefined ? undefined : () => defaire(suivante, reste));
		if (derniere !== undefined) dire(texte, { annuler: () => defaire(derniere, avant) });
	};

	/** `le` null : ces réseaux quittent le calendrier. Rend faux quand Régie refuse, et le dit. */
	const planifier = (video: Id, reseaux: Reseau[], le: string | null): Promise<boolean> => suivre(video, async () => {
		try {
			const { action } = await aSonTour(video, () => agir({ type: 'planifier', video, reseaux, le }));
			poserSorties(client, video, (sorties) => prevoir(sorties, reseaux, le));
			direFait(le === null ? T.RETIREE : T.prevue(le, Date.now()), [action]);
			return true;
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
			return false;
		}
	});

	/** Un réseau après l'autre. Rend ceux qui sont notés : au premier refus, les suivants ne partent pas. */
	const constater = (video: Id, constats: Constat[]): Promise<Reseau[]> => suivre(video, async () => {
		const notes: Reseau[] = [];
		const actions: (Id | null)[] = [];
		try {
			for (const { reseau, le, lien } of constats) {
				actions.push((await aSonTour(video, () => agir({ type: 'constater', video, reseau, le, lien }))).action);
				poserSorties(client, video, (sorties) => noterEnLigne(sorties, reseau, le, lien));
				notes.push(reseau);
			}
			direFait(constats.every(({ le }) => le === null) ? T.DEDITE : T.notee(notes), actions);
		} catch (cause) {
			const { message } = enErreur(cause);
			dire(notes.length === 0 ? message : T.noteeEnPartie(notes, message), { erreur: true });
		}
		return notes;
	});

	return { planifier, constater, enRoute };
}
