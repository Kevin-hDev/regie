// Ce que Régie garde pour elle : le cache et les copies des montages, qui se refont, et les anciennes versions, qu'on ne vide qu'en deux clics.
import { useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { cleDe } from '../../donnees/cles.ts';
import { useAction } from '../../donnees/useAction.ts';
import type { Reste } from '../../plateforme/contrat/Reste.ts';
import type { Restes as Gardes } from '../../plateforme/contrat/Restes.ts';
import { enErreur } from '../../plateforme/plateforme.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/menage.ts';

export function Restes({ restes }: { restes: Gardes }) {
	const { agir, enCours } = useAction();
	const client = useQueryClient();
	const [sur, setSur] = useState(false);
	const [vide, setVide] = useState<Reste | null>(null);
	const [refus, setRefus] = useState<string | null>(null);
	const vider = (reste: Reste) => {
		setRefus(null);
		agir({ type: 'vider_reste', reste }).then(
			() => client.invalidateQueries({ queryKey: cleDe({ type: 'menage' }) }).then(() => setVide(reste)),
			(cause: unknown) => setRefus(enErreur(cause).message),
		);
	};
	const versions = () => {
		if (!sur) return setSur(true);
		setSur(false);
		vider('versions');
	};
	return (
		<section className="partie-menage" aria-labelledby="titre-restes">
			<h2 id="titre-restes">{T.RESTES}</h2>
			<ul>
				<li>
					<div>
						<p>{T.cacheGarde(restes.cache)}</p>
						{vide === 'cache' && restes.cache > 0 && <p className="discret petit">{fr(T.RESTE_SERT)}</p>}
					</div>
					<Bouton enCours={enCours} aria-label={T.VIDER_CACHE} onClick={() => vider('cache')}>{T.VIDER}</Bouton>
				</li>
				<li>
					<div>
						<p>{T.copiesGardees(restes.copies)}</p>
						{vide === 'copies' && restes.copies > 0 && <p className="discret petit">{fr(T.RESTE_SERT)}</p>}
					</div>
					<Bouton enCours={enCours} aria-label={T.VIDER_COPIES} onClick={() => vider('copies')}>{T.VIDER}</Bouton>
				</li>
				<li>
					<div><p>{T.versionsGardees(restes.versions)}</p></div>
					{/* Le premier clic s'oublie dès qu'on s'en va ; la retenue du clic évite qu'un double clic confirme. */}
					<Bouton enCours={enCours} className={sur ? 'arrete' : ''} aria-label={sur ? undefined : T.VIDER_VERSIONS} onClick={versions} onBlur={() => setSur(false)}>{sur ? T.VIDER_SUR : T.VIDER}</Bouton>
				</li>
			</ul>
			{refus !== null && <p className="souci" role="alert">{fr(refus)}</p>}
		</section>
	);
}
