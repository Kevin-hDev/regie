import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { aller } from '../../coquille/route.ts';
import { useAction } from '../../donnees/useAction.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { QUITTER_EXEMPLE, fichiersGardes } from '../../textes/lancement.ts';

export function QuitterExemple() {
	const { agir, enCours } = useAction();
	const dire = useAvis();
	const quitter = async () => {
		try {
			const { exemple_garde } = await agir({ type: 'quitter_exemple' });
			aller('');
			if (exemple_garde) dire(fichiersGardes(exemple_garde), { reste: true });
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	return <Bouton enCours={enCours} onClick={quitter}>{QUITTER_EXEMPLE}</Bouton>;
}
