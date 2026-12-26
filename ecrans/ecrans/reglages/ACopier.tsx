import { Copier } from '../../composants/Copier.tsx';
import { fr } from '../../textes/francais.ts';

/** `texte` se copie au caractère près : il ne passe pas par `fr`. */
export function ACopier({ titre, aide, texte, quoi }: { titre: string; aide: string; texte: string; quoi: string }) {
	return (
		<div role="group" aria-label={titre}>
			<h3>{titre}</h3>
			<p className="discret petit">{fr(aide)}</p>
			<pre className="a-copier">{texte}</pre>
			<div className="boutons"><Copier texte={texte} quoi={quoi} /></div>
		</div>
	);
}
