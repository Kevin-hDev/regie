// La recherche partout, en haut d'un écran. Entrée mène aux trouvailles.
import { useState, type KeyboardEvent } from 'react';
import { Recherche } from '../composants/Champ.tsx';
import { RECHERCHE_CARACTERES } from '../plateforme/contrat/bornes.ts';
import { RECHERCHER_PARTOUT } from '../textes/coquille.ts';
import { aller, lien } from './route.ts';

export function RechercheGlobale({ depart = '' }: { depart?: string }) {
	const [texte, setTexte] = useState(depart);
	const surTouche = (evenement: KeyboardEvent) => {
		if (evenement.key !== 'Enter' || texte.trim() === '') return;
		aller(lien(`recherche?q=${encodeURIComponent(texte.trim())}`));
	};
	// display: contents : le champ reste l'enfant direct de la barre d'outils.
	return (
		<div style={{ display: 'contents' }} onKeyDown={surTouche}>
			<Recherche nom={RECHERCHER_PARTOUT} valeur={texte} quand={(valeur) => setTexte(valeur.slice(0, RECHERCHE_CARACTERES))} />
		</div>
	);
}
