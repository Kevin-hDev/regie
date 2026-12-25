// En haut de « À trier » : ranger tout le lot d'un geste.
import { useRef } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { fr } from '../../textes/francais.ts';
import { ABANDONNEES, DEJA_PUBLIEES, EN_COURS, TOUT_CLASSER, aClasser } from '../../textes/videos.ts';
import { sectionsEtapes, type useClassement } from './classement.ts';

type Props = { ids: string[]; listes: ListeEtapes[] } & Pick<ReturnType<typeof useClassement>, 'classer' | 'enCours'>;

export function ATrier({ ids, listes, classer, enCours }: Props) {
	const lot = useRef<HTMLElement>(null);
	useRetourDansEcran(lot);
	return (
		<section ref={lot} className="a-trier" aria-label={TOUT_CLASSER}>
			<p>{fr(aClasser(ids.length))}</p>
			<div>
				<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'publiee' })}>{DEJA_PUBLIEES}</Bouton>
				<Menu nom={EN_COURS} texte={EN_COURS} sections={sectionsEtapes(listes, (etape) => classer(ids, etape), { fins: [] })} />
				<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'abandonnee' })}>{ABANDONNEES}</Bouton>
			</div>
		</section>
	);
}
