// Une valeur qui se corrige là où elle se lit, par les gestes du titre d'une vidéo.
import { Pencil } from 'lucide-react';
import { useRef, useState, type KeyboardEvent, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { BoutonIcone } from '../../composants/Bouton.tsx';
import { LIEN_CARACTERES, NOM_CARACTERES, RETOUR_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import type { Id } from '../../plateforme/contrat/Id.ts';
import { CHAMPS, EXEMPLE_LIEN, modifier as nomModifier } from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { useGeste } from './geste.ts';

type ChampTexte = keyof typeof CHAMPS;
const MAX: Record<ChampTexte, number> = { titre: NOM_CARACTERES, auteur: NOM_CARACTERES, lien: LIEN_CARACTERES, credit: RETOUR_CARACTERES };

type Commun = { element: Id; champ: ChampTexte; valeur: string; /** Plusieurs lignes à l'écran. */ lignes?: number };
type Props = Commun & { ouvert: boolean; quand: (ouvert: boolean) => void; /** Ce qui se lit tant qu'on n'écrit pas. */ children: ReactNode };

function Saisie({ element, champ, valeur, lignes, clore }: Commun & { clore: (rendre: boolean) => void }) {
	const saisie = useRef<HTMLInputElement & HTMLTextAreaElement>(null);
	const [texte, setTexte] = useState(valeur);
	const { modifier, enCours } = useGeste(element);
	/** Entrée fait partir la saisie, et sa fermeture retire le clavier au champ : elle ne doit pas repartir. */
	const finie = useRef(false);
	const quitter = () => { finie.current = true; clore(document.activeElement === saisie.current); };
	const envoyer = async () => {
		if (finie.current) return;
		finie.current = true;
		const nouveau = texte.trim();
		// Un élément a toujours un titre : vidé, il garde le sien.
		if (nouveau !== valeur && !(champ === 'titre' && nouveau === '')) await modifier({ type: champ, texte: nouveau });
		quitter();
	};
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key === 'Escape') {
			// Sinon la fenêtre qui porte la fiche se fermerait avec la saisie.
			evenement.preventDefault();
			evenement.stopPropagation();
			if (!finie.current) quitter();
		}
		if (evenement.key === 'Enter' && !evenement.shiftKey && !evenement.nativeEvent.isComposing) {
			evenement.preventDefault();
			void envoyer();
		}
	};
	const commun = {
		ref: saisie, className: 'saisie', value: texte, maxLength: MAX[champ], placeholder: champ === 'lien' ? EXEMPLE_LIEN : undefined, readOnly: enCours, autoFocus: true, 'aria-label': fr(CHAMPS[champ]),
		onChange: ({ target }: { target: { value: string } }) => setTexte(target.value),
		onFocus: ({ target }: { target: { select: () => void } }) => target.select(), onBlur: () => void envoyer(), onKeyDown: surTouche,
	};
	return lignes === undefined ? <input type="text" autoComplete="off" {...commun} /> : <textarea rows={lignes} {...commun} />;
}

export function ChampSurPlace({ ouvert, quand, children, ...saisie }: Props) {
	const crayon = useRef<HTMLButtonElement>(null);
	const clore = (rendre: boolean) => { flushSync(() => quand(false)); if (rendre) crayon.current?.focus(); };
	if (ouvert) return <Saisie {...saisie} clore={clore} />;
	return <div className="valeur-lue">{children}<BoutonIcone ref={crayon} icone={Pencil} nom={nomModifier(CHAMPS[saisie.champ])} onClick={() => quand(true)} /></div>;
}
