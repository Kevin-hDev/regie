// En bas de la liste : ce que l'utilisateur en a retiré, et de quoi le remettre.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { useAnnulation } from '../../donnees/useAnnulation.ts';
import type { SonsRetires as Retires } from '../../plateforme/contrat/SonsRetires.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import { REMETTRE_DOSSIER } from '../../textes/reglages.ts';
import { REMIS, remettreLesSons, sonsRetires } from '../../textes/sons.ts';

export function SonsRetires({ retires }: { retires: Retires[] }) {
	const { agir } = useAction();
	const { direAvecAnnuler } = useAnnulation();
	const dire = useAvis();
	const rendre = async (source: string) => {
		try {
			direAvecAnnuler(REMIS, await agir({ type: 'rendre_sons_trouves', source }));
		} catch (cause) {
			dire(enErreur(cause).message, { erreur: true });
		}
	};
	return retires.map(({ source, nom, sons }) => (
		<p key={source} className="discret petit sons-retires">
			{fr(sonsRetires(sons, retires.length > 1 ? nom : null))} ·{' '}
			<Bouton genre="lien" aria-label={fr(remettreLesSons(nom))} onClick={() => void rendre(source)}>{REMETTRE_DOSSIER}</Bouton>
		</p>
	));
}
