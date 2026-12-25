// Un travail long d'un écran : demandé d'ici, suivi d'où qu'il vienne, arrêté. Il se retrouve en revenant sur l'écran.
import { useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import type { Action } from '../plateforme/contrat/Action.ts';
import type { Id } from '../plateforme/contrat/Id.ts';
import type { Travail } from '../plateforme/contrat/Travail.ts';
import { enErreur } from '../plateforme/plateforme.ts';
import { aSonTour } from './envois.ts';
import { ajouterTravail } from './relecture.ts';
import { useAction } from './useAction.ts';
import { useLecture } from './useLecture.ts';

export const tourne = ({ etat }: Travail): boolean => etat.type === 'en_attente' || etat.type === 'en_cours';

type Demande = Extract<Action, { type: 'ecouter' | 'telecharger_modele' | 'choisir_modele' }>;

/** video null : un travail qui ne concerne aucune vidéo. */
export function useTravail(genre: Travail['genre'], video: Id | null) {
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const [lance, setLance] = useState<Id | null>(null);
	const [refus, setRefus] = useState<string | null>(null);
	const travaux = useLecture({ type: 'travaux' }).donnees ?? [];
	// Celui lancé d'ici se suit aussi par son identifiant : le contrat ne dit pas le genre de la copie d'un modèle choisi.
	const siens = travaux.filter((un) => (un.genre === genre && un.video === video) || un.id === lance);
	const travail = siens.find(tourne) ?? siens.at(-1) ?? null;
	const etat = travail?.etat ?? null;
	const actif = travail !== null && tourne(travail);
	const refuse = (cause: unknown) => setRefus(enErreur(cause).message);
	return {
		etat, /** Il part, il attend ou il tourne : un second ne se lance pas. */ enRoute: enCours || actif,
		/** Pourquoi le dernier n'a pas abouti. */ erreur: refus ?? (etat?.type === 'echec' ? etat.message : null),
		lancer: (demande: Demande) => {
			setRefus(null);
			aSonTour(video, () => agir(demande)).then((parti) => {
				setLance(parti.id);
				// Son annonce arrive par un autre chemin, avant ou après cette réponse : la plus récente est la bonne.
				client.setQueryData<Travail[]>(['travaux'], (avant) => (avant?.some(({ id }) => id === parti.id) ? avant : avant && ajouterTravail(avant, parti)));
			}).catch(refuse);
		},
		/** null : rien à arrêter. */
		arreter: actif ? () => { setRefus(null); agir({ type: 'arreter_travail', travail: travail.id }).catch(refuse); } : null,
	};
}
export type SuiviTravail = ReturnType<typeof useTravail>;
