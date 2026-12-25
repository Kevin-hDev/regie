import { Check, Copy } from 'lucide-react';
import { useEffect, useState } from 'react';
import { COPIE, COPIE_BLOQUEE, COPIER } from '../textes/composants.ts';
import { useAvis } from './Avis.tsx';
import { Bouton } from './Bouton.tsx';

const REPONSE_MS = 2000;

/** Copie un texte tel quel, et répond « Copié ». */
export function Copier({ texte, nom = COPIER, quoi }: { texte: string; nom?: string; /** Pour un lecteur d'écran : ce qui est copié. */ quoi?: string }) {
	const dire = useAvis();
	const [copie, setCopie] = useState(false);
	useEffect(() => {
		if (!copie) return;
		const minuteur = setTimeout(() => setCopie(false), REPONSE_MS);
		return () => clearTimeout(minuteur);
	}, [copie]);
	const copier = () => {
		// Hors d'une page sûre, le presse-papiers n'existe pas du tout.
		const essai = navigator.clipboard ? navigator.clipboard.writeText(texte) : Promise.reject(new Error('sans presse-papiers'));
		essai.then(() => setCopie(true), () => dire(COPIE_BLOQUEE, { erreur: true }));
	};
	return <Bouton icone={copie ? Check : Copy} onClick={copier} aria-label={quoi && !copie ? `${nom} ${quoi}` : undefined}>{copie ? COPIE : nom}</Bouton>;
}
