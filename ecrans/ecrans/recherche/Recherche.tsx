// La recherche dans toutes les vidéos. L'adresse dit ce qu'on cherche : elle suit la frappe avec un court délai.
import { Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { Recherche as Saisie } from '../../composants/Champ.tsx';
import { Message } from '../../composants/Zone.tsx';
import { Ecran } from '../../coquille/Ecran.tsx';
import { noterParametres } from '../../coquille/route.ts';
import { RECHERCHE_CARACTERES } from '../../plateforme/contrat/bornes.ts';
import { RECHERCHER_PARTOUT } from '../../textes/coquille.ts';
import { TITRES } from '../../textes/ecrans.ts';
import { QUOI_CHERCHER } from '../../textes/recherche.ts';
import { Trouvailles } from './Trouvailles.tsx';
import './recherche.css';

const DELAI_MS = 200;

export function Recherche({ texte }: { texte: string }) {
	const cherche = texte.slice(0, RECHERCHE_CARACTERES);
	/** Ce qui est tapé et pas encore dans l'adresse ; null : le champ montre l'adresse. */
	const [frappe, setFrappe] = useState<string | null>(null);
	useEffect(() => {
		if (frappe === null) return;
		const minuteur = setTimeout(() => { noterParametres({ q: frappe }); setFrappe(null); }, DELAI_MS);
		return () => clearTimeout(minuteur);
	}, [frappe]);
	return (
		<Ecran titre={TITRES.recherche} outils={<Saisie nom={RECHERCHER_PARTOUT} valeur={frappe ?? cherche} quand={(valeur) => setFrappe(valeur.slice(0, RECHERCHE_CARACTERES))} />}>
			<div className="resultats">
				{cherche.trim() === '' ? <Message icone={Search} texte={QUOI_CHERCHER} /> : <Trouvailles texte={cherche.trim()} />}
			</div>
		</Ecran>
	);
}
