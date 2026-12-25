// Le journal, à montrer à qui aide à comprendre une panne.
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { usePlateforme } from '../../plateforme/contexte.tsx';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/aPropos.ts';
import { fr } from '../../textes/francais.ts';

export function Journal() {
	const plateforme = usePlateforme();
	const dire = useAvis();
	const montrer = () => void plateforme.montrer({ type: 'journal' }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true }));
	return (
		<section aria-label={T.JOURNAL}>
			<h2>{T.JOURNAL}</h2>
			<p>{fr(T.PHRASE_JOURNAL)}</p>
			<div className="boutons"><Bouton onClick={montrer}>{T.MONTRER_JOURNAL}</Bouton></div>
		</section>
	);
}
