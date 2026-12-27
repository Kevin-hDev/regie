import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/langue.ts';
import { MenuLangue } from '../lancement/MenuLangue.tsx';

export function Langue() {
	return (
		<section aria-label={T.TITRE}>
			<h2>{T.TITRE}</h2>
			<p>{fr(T.PHRASE)}</p>
			<MenuLangue />
		</section>
	);
}
