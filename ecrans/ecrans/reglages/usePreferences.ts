// Les habitudes gardées par Régie, et de quoi les changer : la valeur montrée reste celle que le moteur a confirmée.
import { useQueryClient } from '@tanstack/react-query';
import { useRef } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Action } from '../../plateforme/contrat/Action.ts';
import type { Preference } from '../../plateforme/contrat/Preference.ts';
import { enErreur } from '../../plateforme/plateforme.ts';

type Geste = Extract<Action, { type: 'changer_preference' | 'ouvrir_au_demarrage' | 'demander_notifications' }>;

export function usePreferences() {
	const { donnees: vues, etat, reessayer } = useLecture({ type: 'preferences' });
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const dire = useAvis();
	/** Deux clics rapides n'envoient qu'une fois. */
	const enRoute = useRef(new Set<string>());
	const envoyer = (cle: string, geste: Geste) => {
		if (enRoute.current.has(cle)) return;
		enRoute.current.add(cle);
		agir(geste).then(
			(neuves) => client.setQueryData(cleDe({ type: 'preferences' }), neuves),
			(cause: unknown) => { dire(enErreur(cause).message, { erreur: true }); reessayer(); },
		).finally(() => enRoute.current.delete(cle));
	};
	const changer = (preference: Preference) => envoyer(preference.nom, { type: 'changer_preference', preference });
	return { vues, etat, reessayer, envoyer, changer, enCours };
}
