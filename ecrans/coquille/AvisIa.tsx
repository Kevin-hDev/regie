// Une IA vient d'écrire : Régie le dit, avec de quoi le défaire. L'avis suivant remplace celui-ci ; l'historique garde tout.
// Un envoi préparé par elle reste affiché : le lien ne vit que quelques minutes, et rien d'autre ne le montre en grand. Un retour à une
// sauvegarde aussi : il défait le travail récent, et l'historique n'en garde pas de ligne.
import { useEffect } from 'react';
import { useAvis } from '../composants/Avis.tsx';
import { useAnnulation } from '../donnees/useAnnulation.ts';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { ENVOI_PREPARE, RETOUR_FAIT, VOIR_LES_SAUVEGARDES, VOIR_LE_CODE, uneIa } from '../textes/porteIa.ts';
import { rouvrir } from '../ecrans/envoi/demande.ts';
import { lienReglages } from '../ecrans/reglages/categories.ts';
import { aller } from './route.ts';

export function AvisIa() {
	const plateforme = usePlateforme();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	useEffect(() => plateforme.ecouter((evenement) => {
		if (evenement.type === 'par_ia') direAvecAnnuler(uneIa(evenement.quoi), evenement);
		if (evenement.type === 'envoi_par_ia') dire(ENVOI_PREPARE, { gestes: [{ nom: VOIR_LE_CODE, faire: rouvrir }], reste: true });
		if (evenement.type === 'retour_par_ia') dire(RETOUR_FAIT, { gestes: [{ nom: VOIR_LES_SAUVEGARDES, faire: () => aller(lienReglages('dossiers')) }], reste: true });
	}), [plateforme, dire, direAvecAnnuler]);
	return null;
}
