import { aSonTour } from '../../donnees/envois.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { Compte } from '../../plateforme/contrat/Compte.ts';

const FILE = 'comptes';

/** Régie reçoit tous les comptes d'un bloc : chaque changement attend le précédent, puis se calcule sur ce qu'elle garde à ce moment-là. `changer` rejette une ErreurRegie. */
export function useComptes() {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation(FILE);
	const changer = async (texte: string, suite: (comptes: Compte[]) => Compte[]) => {
		direAvecAnnuler(texte, await aSonTour(FILE, async () => {
			const { atelier } = await agir({ type: 'demarrage' });
			return agir({ type: 'changer_comptes', comptes: suite(atelier?.fiche.comptes ?? []) });
		}));
	};
	return { changer, enCours };
}
