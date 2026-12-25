// Les mêmes sorties que le graphique, avec toutes leurs mesures.
import { useState } from 'react';
import { Tableau, type Colonne, type Tri } from '../../composants/Tableau.tsx';
import { lienVideo } from '../../coquille/route.ts';
import * as T from '../../textes/chiffres.ts';
import { fr } from '../../textes/francais.ts';
import { jour } from '../../textes/temps.ts';
import type { Ligne } from './lignes.ts';

const pasNote = <span className="discret">{T.PAS_NOTE}</span>;

const COLONNES: Colonne<Ligne>[] = [
	{ cle: 'video', titre: T.VIDEO, tri: ({ titre }) => titre, rendu: ({ video, titre }) => <a className="coupe" href={lienVideo(video, 'sorties')}>{fr(titre)}</a> },
	{ cle: 'sortie', titre: T.SORTIE, tri: ({ le }) => Date.parse(le), rendu: ({ le }) => jour(le) },
	...(Object.keys(T.MESURES) as T.Mesure[]).map((mesure): Colonne<Ligne> => ({ cle: mesure, titre: T.MESURES[mesure].court, nombre: true, tri: (ligne) => ligne[mesure], rendu: (ligne) => (ligne[mesure] === null ? pasNote : `${T.valeur(mesure, ligne[mesure])}${ligne.anciennes.includes(mesure) ? T.ANCIENNE : ''}`) })),
	{ cle: 'releve', titre: T.RELEVE_LE, tri: ({ releve_le }) => (releve_le === null ? null : Date.parse(releve_le)), rendu: ({ releve_le }) => (releve_le === null ? pasNote : jour(releve_le)) },
];

export function TableauChiffres({ lignes }: { lignes: Ligne[] }) {
	const [tri, setTri] = useState<Tri>({ colonne: 'sortie', descendant: true });
	return (
		<>
			<Tableau nom={T.CHIFFRES} lignes={lignes} colonnes={COLONNES} cle={({ cle }) => cle} triPar={tri} quandTri={setTri} />
			{lignes.some(({ anciennes }) => anciennes.length > 0) && <p className="note discret petit">{fr(T.ANCIENNE_DIT)}</p>}
		</>
	);
}
