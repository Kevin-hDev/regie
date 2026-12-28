import { Languages } from 'lucide-react';
import { useAvis } from '../../composants/Avis.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useAction } from '../../donnees/useAction.ts';
import { langue } from '../../langue/dire.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import * as T from '../../textes/langue.ts';

/** Régie annonce la nouvelle langue, et la page se relit (langue/choisir.ts). */
export function MenuLangue() {
	const { agir } = useAction();
	const dire = useAvis();
	const choisir = (voulue: typeof T.LANGUES[number][0]) => { if (voulue !== langue()) agir({ type: 'changer_langue', langue: voulue }).catch((cause: unknown) => dire(enErreur(cause).message, { erreur: true })); };
	return <Menu nom={T.TITRE} texte={T.LANGUES.find(([une]) => une === langue())?.[1]} icone={Languages} sections={[{ unSeul: true, entrees: T.LANGUES.map(([une, nom]) => ({ cle: une, texte: nom, coche: une === langue(), faire: () => choisir(une) })) }]} />;
}
