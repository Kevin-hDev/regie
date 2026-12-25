import { Bouton } from '../../composants/Bouton.tsx';
import { Feuille } from '../../composants/Feuille.tsx';
import { useLecture } from '../../donnees/useLecture.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { RETRAIT_REFUSE } from '../../textes/bibliotheque.ts';
import { FERMER } from '../../textes/composants.ts';
import { fr } from '../../textes/francais.ts';
import { LiensVideos } from './Fiche.tsx';

/** Régie refuse de retirer ce qui sert encore : lesquelles, pour aller s'en occuper. */
export function RetraitRefuse({ element, message, quandFerme }: { element: Id; message: string; quandFerme: () => void }) {
	const { donnees } = useLecture({ type: 'element', element });
	return (
		<Feuille titre={RETRAIT_REFUSE} quandFerme={quandFerme} actions={<Bouton genre="fort" onClick={quandFerme}>{FERMER}</Bouton>}>
			<p role="alert">{fr(message)}</p>
			{donnees && <LiensVideos videos={donnees.videos} />}
		</Feuille>
	);
}
