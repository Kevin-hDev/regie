// Où l'on est dans les réglages : une colonne, ou un menu quand la place manque.
import { Menu } from '../../composants/Menu.tsx';
import { aller } from '../../coquille/route.ts';
import { CATEGORIE } from '../../textes/categoriesReglages.ts';
import { CATEGORIES, LISTE, lienReglages, type Categorie } from './categories.ts';

export function ChoixCategorie({ choisie }: { choisie: Categorie }) {
	const entrees = LISTE.map((une) => ({ cle: une, texte: CATEGORIES[une].nom, coche: une === choisie, faire: () => aller(lienReglages(une)) }));
	return (
		<>
			<nav className="categories" aria-label={CATEGORIE}>
				{LISTE.map((une) => {
					const { nom, icone: Icone } = CATEGORIES[une];
					return <a key={une} href={lienReglages(une)} aria-current={une === choisie ? 'page' : undefined}><Icone className="icone" aria-hidden /><span>{nom}</span></a>;
				})}
			</nav>
			<div className="categories-menu"><Menu nom={CATEGORIE} texte={CATEGORIES[choisie].nom} icone={CATEGORIES[choisie].icone} sections={[{ unSeul: true, entrees }]} /></div>
		</>
	);
}
