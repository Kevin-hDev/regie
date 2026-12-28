// Ce que l'utilisateur laisse faire à son IA : une case par droit, toutes cochées au départ.
import { useId } from 'react';
import { Case } from '../../composants/Case.tsx';
import { Zone } from '../../composants/Zone.tsx';
import * as T from '../../textes/droitsIa.ts';
import { fr } from '../../textes/francais.ts';
import { usePreferences } from './usePreferences.ts';

function Toujours({ titre, choses, note }: { titre: string; choses: string[]; note?: string }) {
	return (
		<div role="group" aria-label={titre}>
			<h3>{titre}</h3>
			<ul>{choses.map((chose) => <li key={chose}>{fr(chose)}</li>)}</ul>
			{note && <p className="discret petit">{fr(note)}</p>}
		</div>
	);
}

export function DroitsIa() {
	const { vues, etat, reessayer, permettre } = usePreferences();
	const id = useId();
	return (
		<section className="porte-ia" aria-label={T.CE_QUE_TU_PERMETS}>
			<h2>{T.CE_QUE_TU_PERMETS}</h2>
			<Zone etat={etat} vide={vues === undefined} siVide={null} reessayer={reessayer}>
				{vues && (
					<>
						<p>{fr(T.DECOCHE)}</p>
						{T.DROITS.map(([titre, droits]) => (
							<div key={titre} role="group" aria-label={titre}>
								<h3>{titre}</h3>
								<ul className="cases">
									{droits.map(([droit, nom, aide]) => (
										<li key={droit}>
											<Case nom={nom} nommee coche={!vues.preferences.refus_ia.includes(droit)} decrite={`${id}${droit}`} quand={(permis) => permettre(droit, permis)} />
											<p id={`${id}${droit}`} className="discret petit">{fr(aide)}</p>
										</li>
									))}
								</ul>
							</div>
						))}
						<div className="droits">
							<Toujours titre={T.TOUJOURS_PERMIS} choses={T.PERMIS} note={T.TES_NOTES_COMPRISES} />
							<Toujours titre={T.TOUJOURS_A_TOI} choses={T.A_TOI} />
						</div>
						<p className="discret petit">{fr(T.HORS_DE_REGIE)}</p>
					</>
				)}
			</Zone>
		</section>
	);
}
