// Les chiffres relevés pour une sortie : le dernier, puis tous ceux d'avant.
import { Pencil } from 'lucide-react';
import { useState } from 'react';
import { Bouton, BoutonIcone } from '../../../composants/Bouton.tsx';
import { deuxPoints } from '../../../langue/ponctuation.ts';
import type { Releve } from '../../../plateforme/contrat/Releve.ts';
import type { Sortie } from '../../../plateforme/contrat/Sortie.ts';
import * as T from '../../../textes/chiffres.ts';
import { fr } from '../../../textes/francais.ts';
import { jourHeure } from '../../../textes/temps.ts';

const notees = ({ chiffres }: Releve) => (Object.keys(T.MESURES) as T.Mesure[]).flatMap((mesure) => (chiffres[mesure] === null ? [] : [T.phrase(mesure, chiffres[mesure])])).join(' · ');
const date = ({ le, par }: Releve) => `${T.releveDu(jourHeure(le))}${T.VENU_DE[par] === undefined ? '' : ` · ${T.VENU_DE[par]}`}`;

type Props = { nom: string; sortie: Sortie; noter: (releve: Releve | null) => void };

export function Releves({ nom, sortie, noter }: Props) {
	const [tous, setTous] = useState(false);
	// Triés puis retournés : de deux relevés à la même minute, le dernier noté passe devant, comme pour le moteur.
	const releves = [...sortie.releves].sort((a, b) => Date.parse(a.le) - Date.parse(b.le)).reverse();
	const [dernier] = releves;
	return (
		<div className="releves">
			{dernier && <p className="petit">{fr(notees(dernier))}<br /><span className="discret">{fr(date(dernier))}</span></p>}
			<div className="boutons">
				<Bouton onClick={() => noter(null)} aria-label={fr(deuxPoints(T.NOTER_LES_CHIFFRES, nom))}>{T.NOTER_LES_CHIFFRES}</Bouton>
				{releves.length > 1 && <Bouton genre="lien" aria-expanded={tous} onClick={() => setTous(!tous)}>{T.TOUS_LES_RELEVES}</Bouton>}
			</div>
			{tous && releves.length > 1 && (
				<ul aria-label={fr(deuxPoints(T.TOUS_LES_RELEVES, nom))}>
					{releves.map((releve, rang) => {
						const ecart = T.ecart('vues', releves[rang + 1]?.chiffres.vues ?? null, releve.chiffres.vues);
						return (
							<li key={releve.id}>
								<p className="petit"><span className="discret">{fr(date(releve))}</span><br />{fr(notees(releve))}{ecart !== '' && <span className="discret">{' · '}{T.MESURES.vues.court} {ecart}</span>}</p>
								<BoutonIcone icone={Pencil} nom={fr(deuxPoints(T.CORRIGER_LE_RELEVE, jourHeure(releve.le)))} onClick={() => noter(releve)} />
							</li>
						);
					})}
				</ul>
			)}
		</div>
	);
}
