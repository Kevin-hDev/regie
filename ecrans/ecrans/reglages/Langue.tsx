import { Languages } from 'lucide-react';
import { Menu } from '../../composants/Menu.tsx';
import { useAvis } from '../../composants/Avis.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { langue } from '../../langue/dire.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/langue.ts';

/** Régie annonce la nouvelle langue, et la page se relit (langue/choisir.ts). */
export function Langue() {
	const { agir } = useAction();
	const dire = useAvis();
	const choisir = (voulue: typeof T.LANGUES[number][0]) => { if (voulue !== langue()) agir({ type: 'changer_langue', langue: voulue }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true })); };
	return (
		<section aria-label={T.TITRE}>
			<h2>{T.TITRE}</h2>
			<p>{fr(T.PHRASE)}</p>
			<Menu nom={T.TITRE} texte={T.LANGUES.find(([une]) => une === langue())?.[1]} icone={Languages} sections={[{ unSeul: true, entrees: T.LANGUES.map(([une, nom]) => ({ cle: une, texte: nom, coche: une === langue(), faire: () => choisir(une) })) }]} />
		</section>
	);
}
