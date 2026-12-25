// Sous la liste : ce qu'on peut faire des vidéos choisies.
import { useRef } from 'react';
import { useBasOccupe } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { ACTIONS, CHANGER_ETAPE, MARQUER_ABANDONNEE, MARQUER_PUBLIEE, RETIRER, choisies } from '../../textes/videos.ts';
import { sectionsEtapes, type useClassement } from './classement.ts';

type Props = { ids: string[]; listes: ListeEtapes[]; /** Classer « En ligne » ne noterait aucune sortie : chaque vidéo s'y dit une par une, avec son heure et son lien. */ programmees: boolean } & Pick<ReturnType<typeof useClassement>, 'classer' | 'retirer' | 'enCours'>;

export function BarreSelection({ ids, listes, programmees, classer, retirer, enCours }: Props) {
	const barre = useRef<HTMLDivElement>(null);
	useBasOccupe(barre, 'var(--onglets-bas)');
	useRetourDansEcran(barre);
	return (
		<div ref={barre} className="barre-selection" role="toolbar" aria-label={ACTIONS}>
			<p className="discret coupe">{choisies(ids.length)}</p>
			<Menu nom={CHANGER_ETAPE} texte={CHANGER_ETAPE} sections={sectionsEtapes(listes, (etape) => classer(ids, etape))} />
			{!programmees && <Bouton enCours={enCours} onClick={() => classer(ids, { type: 'publiee' })}>{MARQUER_PUBLIEE}</Bouton>}
			<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'abandonnee' })}>{MARQUER_ABANDONNEE}</Bouton>
			<Bouton enCours={enCours} onClick={() => retirer(ids)}>{RETIRER}</Bouton>
		</div>
	);
}
