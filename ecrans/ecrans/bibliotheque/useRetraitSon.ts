// Retirer un son trouvé de la liste (ou tout son sous-dossier), puis choisir le suivant.
import { useAvis } from '../../composants/Avis.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { SonTrouve } from '../../plateforme/contrat/SonTrouve.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { SONS_RETIRES, SON_RETIRE } from '../../textes/sons.ts';

/** Vide pour un son posé à la racine de son dossier : il n'y a pas de sous-dossier à retirer. */
export const sousDossier = ({ chemin }: SonTrouve): string => chemin.slice(0, Math.max(chemin.lastIndexOf('/'), 0));

export function useRetraitSon(sons: SonTrouve[], quandParti: (voisin: SonTrouve | undefined) => void) {
	const { agir, enCours } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	return async (son: SonTrouve, toutLeDossier = false) => {
		if (enCours) return;
		const dossier = toutLeDossier ? sousDossier(son) : '';
		const part = (un: SonTrouve) => un.source === son.source && (dossier === '' ? un.chemin === son.chemin : un.chemin.startsWith(`${dossier}/`));
		const rang = sons.findIndex((un) => un.source === son.source && un.chemin === son.chemin);
		const voisin = sons.slice(rang + 1).find((un) => !part(un)) ?? sons.slice(0, Math.max(rang, 0)).reverse().find((un) => !part(un));
		try {
			const fait = await agir({ type: 'retirer_sons_trouves', sons: [{ source: son.source, chemin: dossier || son.chemin }] });
			direAvecAnnuler(dossier === '' ? SON_RETIRE : SONS_RETIRES, fait);
			quandParti(voisin);
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
}
