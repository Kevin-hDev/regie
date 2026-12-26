// Les trois réponses à « où en est cette vidéo ? », pour une seule ou pour toutes celles qu'on a cochées.
import { useRef } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Menu } from '../../composants/Menu.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { fr } from '../../textes/francais.ts';
import { DEJA_PUBLIEES, EN_COURS, FICHIERS_RESTENT, RETIRER_COURT, abandonnees } from '../../textes/videos.ts';
import { sectionsEtapes, type useClassement } from './classement.ts';

export type Classement = ReturnType<typeof useClassement>;
type Props = { nom: string; ids: string[]; listes: ListeEtapes[]; classement: Classement };

export function Classer({ nom, ids, listes, classement: { classer, retirer, enCours } }: Props) {
	const gestes = useRef<HTMLDivElement>(null);
	useRetourDansEcran(gestes);
	return (
		<div ref={gestes} className="classer" role="toolbar" aria-label={nom} inert={ids.length === 0}>
			<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'publiee' })}>{DEJA_PUBLIEES}</Bouton>
			<Menu nom={EN_COURS} texte={EN_COURS} sections={sectionsEtapes(listes, (etape) => classer(ids, etape), { fins: [] })} />
			<Bouton enCours={enCours} onClick={() => classer(ids, { type: 'abandonnee' })}>{abandonnees(ids.length)}</Bouton>
			<Bouton enCours={enCours} onClick={() => retirer(ids)}>{fr(RETIRER_COURT)}<span className="precision"> {fr(FICHIERS_RESTENT)}</span></Bouton>
		</div>
	);
}
