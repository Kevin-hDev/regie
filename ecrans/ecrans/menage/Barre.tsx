// En bas, dès qu'une case est cochée : ce qui part, l'avertissement s'il peut servir à un montage, et le bouton.
import { useRef } from 'react';
import { useBasOccupe } from '../../composants/Avis.tsx';
import { Bouton } from '../../composants/Bouton.tsx';
import { useRetourDansEcran } from '../../coquille/entrer.ts';
import type { FichierTrouve } from '../../plateforme/contrat/FichierTrouve.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/menage.ts';

export function Barre({ choisis, jeter, enCours, refus }: { choisis: FichierTrouve[]; jeter: () => void; enCours: boolean; refus: string | null }) {
	const barre = useRef<HTMLDivElement>(null);
	useBasOccupe(barre, 'var(--onglets-bas)');
	useRetourDansEcran(barre);
	const projet = choisis.some(({ genre }) => genre === 'video' || genre === 'son');
	return (
		<div ref={barre} className="barre-menage" role="toolbar" aria-label={T.SELECTION}>
			{projet && <p className="souci petit">{fr(T.PROJET)}</p>}
			{refus !== null && <p className="souci" role="alert">{fr(refus)}</p>}
			<div>
				<p>{T.choisis(choisis.length, choisis.reduce((somme, { octets }) => somme + octets, 0))}</p>
				<Bouton genre="fort" enCours={enCours} onClick={jeter}>{T.JETER}</Bouton>
			</div>
		</div>
	);
}
