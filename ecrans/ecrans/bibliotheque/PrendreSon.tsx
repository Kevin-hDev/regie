// Dans la Bibliothèque : « Ajouter » prend le son dans la rubrique regardée, le menu dans une autre.
import { ChevronDown } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { chezLesVoisines, garderClavier } from '../../composants/clavier.ts';
import { Menu } from '../../composants/Menu.tsx';
import { deuxPoints } from '../../langue/ponctuation.ts';
import type { Rayon } from '../../plateforme/contrat/Rayon.ts';
import type { SonTrouve } from '../../plateforme/contrat/SonTrouve.ts';
import { AJOUTER } from '../../textes/bibliotheque.ts';
import { fr } from '../../textes/francais.ts';
import { AJOUTER_AUX, ajouterAilleurs } from '../../textes/sons.ts';
import { useAjouter } from './ajout.ts';

type Props = { son: SonTrouve; rayon: Rayon; /** Pris dans la rubrique regardée. */ quandPris?: (id: string) => void };

export function PrendreSon({ son, rayon, quandPris }: Props) {
	const ajouter = useAjouter();
	const [enCours, setEnCours] = useState(false);
	const prendre = async (vers: Rayon) => {
		if (enCours) return;
		setEnCours(true);
		const ligne = document.activeElement?.closest('.sons-trouves li');
		// La ligne part avec le son : le clavier passe à sa voisine, ou à la liste.
		const rendre = ligne && garderClavier(ligne, [...chezLesVoisines(ligne, '.ligne-musique'), document.querySelector<HTMLElement>('.gauche [role="option"][tabindex="0"]')]);
		const pris = await ajouter(vers, son);
		setEnCours(false);
		if (pris === undefined) return;
		if (vers === rayon) quandPris?.(pris);
		requestAnimationFrame(() => rendre?.());
	};
	return (
		<>
			<Bouton enCours={enCours} aria-label={fr(deuxPoints(AJOUTER, son.titre))} onClick={() => void prendre(rayon)}>{AJOUTER}</Bouton>
			<Menu nom={ajouterAilleurs(son.titre)} icone={ChevronDown} bulle sections={[{ entrees: (Object.keys(AJOUTER_AUX) as (keyof typeof AJOUTER_AUX)[]).map((cle) => ({ cle, texte: AJOUTER_AUX[cle], faire: () => void prendre(cle) })) }]} />
		</>
	);
}
