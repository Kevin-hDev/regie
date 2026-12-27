// Sombre, clair, ou comme l'ordinateur : la fenêtre le pose, la page suit.
import { Menu } from '../../composants/Menu.tsx';
import { Zone } from '../../composants/Zone.tsx';
import * as T from '../../textes/categoriesReglages.ts';
import { usePreferences } from './usePreferences.ts';

export function ChoixTheme() {
	const { vues, etat, reessayer, changer } = usePreferences();
	const actuel = vues?.preferences.theme;
	return (
		<section aria-label={T.THEME}>
			<h2>{T.THEME}</h2>
			<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
				{actuel && <Menu nom={T.THEME} texte={T.THEMES.find(([un]) => un === actuel)?.[1]} sections={[{ unSeul: true, entrees: T.THEMES.map(([un, texte]) => ({ cle: un, texte, coche: un === actuel, faire: () => { if (un !== actuel) changer({ nom: 'theme', valeur: un }); } })) }]} />}
			</Zone>
		</section>
	);
}
