// Sous la liste : ce qu'on peut faire des vidéos choisies.
import { useRef } from 'react';
import { useBasOccupe } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { Case } from '../../composants/Case.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { RETIRER_DE_MONTAGES } from '../../textes/montage.ts';
import { ACTIONS, CHANGER_ETAPE, MARQUER_ABANDONNEE, MARQUER_PUBLIEE, RETIRER, TOUT_CHOISIR, choisies } from '../../textes/videos.ts';
import type { Classement } from './Classer.tsx';
import { sectionsEtapes } from './classement.ts';

type Props = { ids: string[]; listes: ListeEtapes[]; /** Classer « En ligne » ne noterait aucune sortie : chaque vidéo s'y dit une par une, avec son heure et son lien. */ programmees: boolean; /** La page « Montages ». */ montages: boolean; classement: Classement; /** Absent dans les colonnes, où l'on choisit sans case. */ toutChoisir?: { toutes: boolean; quand: (tout: boolean) => void } };

export function BarreSelection({ ids, listes, programmees, montages, classement: { classer, retirer, sortir, enCours }, toutChoisir }: Props) {
	const barre = useRef<HTMLDivElement>(null);
	useBasOccupe(barre, 'var(--onglets-bas)');
	useRetourDansEcran(barre);
	return (
		<div ref={barre} className="barre-selection" role="toolbar" aria-label={ACTIONS}>
			{toutChoisir && <Case nom={TOUT_CHOISIR} nommee coche={toutChoisir.toutes || 'mixte'} quand={toutChoisir.quand} />}
			<p className="discret coupe">{choisies(ids.length)}</p>
			<Menu nom={CHANGER_ETAPE} texte={CHANGER_ETAPE} sections={sectionsEtapes(listes, (etape) => classer(ids, etape))} />
			{!programmees && <Bouton enCours={enCours} onClick={() => classer(ids, { type: 'publiee' })}>{MARQUER_PUBLIEE}</Bouton>}
			<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'abandonnee' })}>{MARQUER_ABANDONNEE}</Bouton>
			{montages && <Bouton enCours={enCours} onClick={() => sortir(ids)}>{RETIRER_DE_MONTAGES}</Bouton>}
			<Bouton enCours={enCours} onClick={() => retirer(ids)}>{RETIRER}</Bouton>
		</div>
	);
}
