import { fr } from '../textes/francais.ts';
import './etat.css';

/** Un état en toutes lettres, précédé d'un point : plein quand c'est fait, creux quand il manque quelque chose. */
export function Etat({ texte, genre }: { texte: string; genre: 'fait' | 'manque' | 'erreur' | 'neutre' }) {
	return <span className="etat" data-genre={genre}><i aria-hidden />{fr(texte)}</span>;
}
