// Les trois boutons de la fenêtre, là où le système ne les dessine pas lui-même.
import { Minus, Square, X } from 'lucide-react';
import { useAvis } from '../composants/Avis.tsx';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { usePlateforme } from '../plateforme/contexte.tsx';
import { enErreur } from '../plateforme/plateforme.ts';
import { FERMER } from '../textes/composants.ts';
import { AGRANDIR, BOUTONS_FENETRE, REDUIRE } from '../textes/coquille.ts';

export function BoutonsFenetre() {
	const { boutons } = usePlateforme();
	const dire = useAvis();
	if (boutons === null) return null;
	const faire = (geste: () => Promise<void>) => () => { geste().catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true })); };
	return (
		<div className="feux" role="group" aria-label={BOUTONS_FENETRE}>
			<BoutonIcone icone={Minus} nom={REDUIRE} onClick={faire(boutons.reduire)} />
			<BoutonIcone icone={Square} nom={AGRANDIR} onClick={faire(boutons.agrandir)} />
			<BoutonIcone icone={X} nom={FERMER} onClick={faire(boutons.fermer)} />
		</div>
	);
}
