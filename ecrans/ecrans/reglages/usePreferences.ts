// Les habitudes gardées par Régie, et de quoi les changer : la valeur montrée reste celle que le moteur a confirmée.
import { useQueryClient } from '@tanstack/react-query';
import { useRef } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { aSonTour } from '../../donnees/envois.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Action } from '../../plateforme/contrat/Action.ts';
import type { DroitIa } from '../../plateforme/contrat/DroitIa.ts';
import type { Preference } from '../../plateforme/contrat/Preference.ts';
import type { PreferencesVues } from '../../plateforme/contrat/PreferencesVues.ts';
import { enErreur } from '../../plateforme/plateforme.ts';

type Geste = Extract<Action, { type: 'changer_preference' | 'ouvrir_au_demarrage' | 'demander_notifications' }>;

export function usePreferences() {
	const { donnees: vues, etat, reessayer } = useLecture({ type: 'preferences' });
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const dire = useAvis();
	/** Deux clics rapides n'envoient qu'une fois. */
	const enRoute = useRef(new Set<string>());
	const partir = (cle: string, faire: () => Promise<PreferencesVues>) => {
		if (enRoute.current.has(cle)) return;
		enRoute.current.add(cle);
		faire().then(
			(neuves) => client.setQueryData(cleDe({ type: 'preferences' }), neuves),
			(cause: unknown) => { dire(enErreur(cause).message, { erreur: true }); reessayer(); },
		).finally(() => enRoute.current.delete(cle));
	};
	const envoyer = (cle: string, geste: Geste) => partir(cle, () => agir(geste));
	const changer = (preference: Preference) => envoyer(preference.nom, { type: 'changer_preference', preference });
	/** Régie reçoit tous les refus d'un bloc : chaque case attend la précédente, puis se calcule sur ce qu'elle garde à ce moment-là. */
	const permettre = (droit: DroitIa, permis: boolean) => partir(`droit ${droit}`, () => aSonTour('droits-ia', async () => {
		const { preferences: { refus_ia } } = await agir({ type: 'preferences' });
		const autres = refus_ia.filter((un) => un !== droit);
		return agir({ type: 'changer_preference', preference: { nom: 'refus_ia', valeur: permis ? autres : [...autres, droit] } });
	}));
	return { vues, etat, reessayer, envoyer, changer, permettre, enCours };
}
