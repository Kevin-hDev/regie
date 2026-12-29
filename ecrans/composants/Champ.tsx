import { Search, X } from 'lucide-react';
import { useId, useRef, type InputHTMLAttributes, type KeyboardEvent, type ReactNode } from 'react';
import { EFFACER_RECHERCHE, RECHERCHER } from '../textes/composants.ts';
import { fr } from '../textes/francais.ts';
import './champ.css';

type Props = { nom: string; valeur: string; quand: (valeur: string) => void; aide?: string; erreur?: string | null; lignes?: number; max?: number; exemple?: string; auClavier?: (evenement: KeyboardEvent) => void; focus?: boolean; /** Ce qui est écrit est en train de partir : plus rien ne s'y tape. */ fige?: boolean; type?: InputHTMLAttributes<HTMLInputElement>['type']; quandQuitte?: () => void; /** Un bouton posé dans la saisie, au bout. */ bouton?: ReactNode };

/** Une saisie avec son nom au-dessus, son aide et son erreur dessous. lignes : plusieurs lignes de texte. */
export function Champ({ nom, valeur, quand, aide, erreur = null, lignes, max, exemple, auClavier, focus, fige, type = 'text', quandQuitte, bouton }: Props) {
	const id = useId();
	const commun = {
		id, value: valeur, maxLength: max, placeholder: exemple && fr(exemple), autoFocus: focus, readOnly: fige, onKeyDown: auClavier, onBlur: quandQuitte,
		'aria-invalid': erreur !== null || undefined, 'aria-describedby': aide || erreur ? `${id}-aide` : undefined,
		onChange: ({ target }: { target: { value: string } }) => quand(target.value),
	};
	return (
		<div className="champ">
			<label htmlFor={id}>{fr(nom)}</label>
			{lignes === undefined ? <span className="champ-saisie"><input type={type} autoComplete="off" {...commun} />{bouton}</span> : <textarea rows={lignes} {...commun} />}
			{(erreur ?? aide) && <p id={`${id}-aide`} className={erreur ? 'erreur' : 'discret'}>{fr(erreur ?? aide ?? '')}</p>}
		</div>
	);
}

/** La recherche d'une barre d'outils. Échap l'efface. */
export function Recherche({ nom, valeur, quand, locale = false }: { nom: string; valeur: string; quand: (valeur: string) => void; /** Celle d'un menu : le raccourci « chercher » ne la vise pas. */ locale?: boolean }) {
	const saisie = useRef<HTMLInputElement>(null);
	const effacer = () => { quand(''); saisie.current?.focus(); };
	return (
		<div className="recherche" role="search">
			<Search className="icone petite" aria-hidden />
			<input ref={saisie} type="text" inputMode="search" enterKeyHint="search" autoComplete="off" data-recherche={locale ? undefined : true} aria-label={fr(nom)} placeholder={RECHERCHER}
				value={valeur} onChange={({ target }) => quand(target.value)}
				onKeyDown={(evenement) => { if (evenement.key === 'Escape' && valeur !== '') { evenement.stopPropagation(); effacer(); } }} />
			{valeur !== '' && <button type="button" aria-label={EFFACER_RECHERCHE} onClick={effacer}><X className="icone petite" aria-hidden /></button>}
		</div>
	);
}
