import { X } from 'lucide-react';
import { useId, useRef, useState } from 'react';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { ETIQUETTES_MAX, ETIQUETTE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { AJOUTER_ETIQUETTE, ETIQUETTES, ETIQUETTES_PLEINES, retirerEtiquette } from '../../textes/bibliotheque.ts';
import { fr, pourChercher } from '../../textes/francais.ts';
import { useGeste } from './geste.ts';

export function Etiquettes({ element, etiquettes }: { element: Id; etiquettes: string[] }) {
	const id = useId();
	const saisie = useRef<HTMLInputElement>(null);
	const [texte, setTexte] = useState('');
	const { modifier, enCours } = useGeste(element);
	const ajouter = async () => {
		const nouvelle = texte.trim();
		if (nouvelle === '') return;
		// « Calme » et « calme » se confondraient dans le filtre.
		if (etiquettes.some((etiquette) => pourChercher(etiquette) === pourChercher(nouvelle))) return setTexte('');
		if (await modifier({ type: 'etiquettes', etiquettes: [...etiquettes, nouvelle] })) setTexte('');
	};
	const retirer = async (etiquette: string, ligne: Element) => {
		const rendre = garderClavier(ligne, [...chezLesVoisines(ligne, 'button'), saisie.current]);
		if (await modifier({ type: 'etiquettes', etiquettes: etiquettes.filter((autre) => autre !== etiquette) })) requestAnimationFrame(rendre);
	};
	return (
		<section aria-labelledby={id}>
			<h3 id={id}>{ETIQUETTES}</h3>
			{etiquettes.length > 0 && (
				<ul className="etiquettes">
					{etiquettes.map((etiquette) => (
						<li key={etiquette}><span className="coupe">{etiquette}</span><button type="button" aria-label={retirerEtiquette(etiquette)} onClick={({ currentTarget }) => void retirer(etiquette, currentTarget.closest('li')!)}><X className="icone petite" aria-hidden /></button></li>
					))}
				</ul>
			)}
			{etiquettes.length >= ETIQUETTES_MAX ? <p className="discret petit">{fr(ETIQUETTES_PLEINES)}</p> : (
				<input ref={saisie} type="text" autoComplete="off" className="saisie" maxLength={ETIQUETTE_CARACTERES} aria-label={fr(AJOUTER_ETIQUETTE)} placeholder={AJOUTER_ETIQUETTE} value={texte} readOnly={enCours}
					onChange={({ target }) => setTexte(target.value)}
					onKeyDown={(evenement) => {
						if (evenement.key === 'Enter' && !evenement.nativeEvent.isComposing) { evenement.preventDefault(); void ajouter(); }
						if (evenement.key === 'Escape' && texte !== '') { evenement.preventDefault(); evenement.stopPropagation(); setTexte(''); }
					}} />
			)}
		</section>
	);
}
