// Claude Code se branche d'un clic : Régie lui donne son mode d'emploi et ses outils. S'il est introuvable ou s'il refuse, deux lignes à copier.
import { Logo } from '../../composants/Logo.tsx';
import { useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { useAvis } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import { useLecture } from '../../donnees/useLecture.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/porteIa.ts';
import { ACopier } from './ACopier.tsx';

export function ClaudeCode({ lignes }: { lignes: string }) {
	const { donnees: etat, etat: { erreur } } = useLecture({ type: 'claude_code' });
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const dire = useAvis();
	const [refuse, setRefuse] = useState(false);
	const brancher = (branche: boolean) => {
		agir({ type: 'brancher_claude', branche }).then(
			(neuf) => { setRefuse(false); client.setQueryData(cleDe({ type: 'claude_code' }), neuf); },
			(cause) => { setRefuse(true); dire(enErreur(cause).message, { erreur: true }); },
		);
	};
	const branche = etat === 'branche';
	if (etat === 'absent' || erreur || (refuse && !branche)) return <ACopier titre={T.POUR_CLAUDE} aide={T.AIDE_CLAUDE} texte={lignes} quoi={T.LES_LIGNES} />;
	return (
		<div role="group" aria-label={T.POUR_CLAUDE}>
			<h3><Logo de="claude" />{T.POUR_CLAUDE}</h3>
			<p className="discret petit">{fr(branche ? T.CLAUDE_BRANCHE : T.CLAUDE_A_BRANCHER)}</p>
			<div className="boutons">
				<Bouton genre={branche ? 'lien' : 'fort'} enCours={enCours || etat === undefined} onClick={() => brancher(!branche)}>{branche ? T.DEBRANCHER : T.BRANCHER}</Bouton>
			</div>
		</div>
	);
}
