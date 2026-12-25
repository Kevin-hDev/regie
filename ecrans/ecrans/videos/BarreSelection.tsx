// Sous la liste : ce qu'on peut faire des vidéos choisies.
import { Bouton } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { ACTIONS, CHANGER_ETAPE, MARQUER_ABANDONNEE, MARQUER_PUBLIEE, RETIRER, choisies } from '../../textes/videos.ts';
import { sectionsEtapes, type useClassement } from './classement.ts';

type Props = { ids: string[]; listes: ListeEtapes[] } & Pick<ReturnType<typeof useClassement>, 'classer' | 'retirer' | 'enCours'>;

export function BarreSelection({ ids, listes, classer, retirer, enCours }: Props) {
	return (
		<div className="barre-selection" role="toolbar" aria-label={ACTIONS}>
			<p className="discret coupe">{choisies(ids.length)}</p>
			<Menu nom={CHANGER_ETAPE} texte={CHANGER_ETAPE} sections={sectionsEtapes(listes, (etape) => classer(ids, etape))} />
			<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'publiee' })}>{MARQUER_PUBLIEE}</Bouton>
			<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'abandonnee' })}>{MARQUER_ABANDONNEE}</Bouton>
			<Bouton enCours={enCours} onClick={() => retirer(ids)}>{RETIRER}</Bouton>
		</div>
	);
}
