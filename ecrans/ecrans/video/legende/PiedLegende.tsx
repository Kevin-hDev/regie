// Sous une légende : sa longueur, la copier, y mettre les crédits de la musique.
import { useAvis } from '../../../composants/Avis.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Copier } from '../../../composants/Copier.tsx';
import * as T from '../../../textes/legendes.ts';
import { ajouterCredits } from './credits.ts';

type Props = { contenu: string; /** null : ce texte ne se modifie pas. */ taper: ((contenu: string) => void) | null; credits: string[]; /** Celle d'un réseau est bornée par Régie. */ bornee?: boolean };

export function PiedLegende({ contenu, taper, credits, bornee = false }: Props) {
	const dire = useAvis();
	const ajouter = () => {
		const suite = ajouterCredits(contenu, credits);
		if (suite === contenu) return dire(T.CREDITS_DEJA_LA);
		taper?.(suite);
		dire(T.CREDITS_AJOUTES);
	};
	const tropLongue = bornee && T.tropLongue(contenu);
	return (
		<div className="pied-legende">
			<p className={tropLongue ? 'souci petit' : 'discret petit'}>{T.compte(contenu, bornee)}</p>
			<div className="boutons">
				{taper !== null && credits.length > 0 && <Bouton onClick={ajouter}>{T.AJOUTER_CREDITS}</Bouton>}
				{contenu !== '' && <Copier texte={contenu} quoi={T.LA_LEGENDE} />}
			</div>
		</div>
	);
}
