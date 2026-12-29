// La police d'un texte, chaque nom précédé de son dessin.
import { useEffect } from 'react';
import { Menu } from '../../../composants/Menu.tsx';
import { chargerPolice } from '../../../montage/chargerPolices.ts';
import { POLICES } from '../../../montage/polices.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/montageDessus.ts';
import './dessus.css';

type Police = { cle: Id; nom: string };
type Props = { valeur: Id; quand: (police: Id) => void; /** Les livrées, et plus tard celles de l'utilisateur. */ polices?: readonly Police[] };

export function ChoixPolice({ valeur, quand, polices = POLICES }: Props) {
	useEffect(() => { for (const { cle } of polices) void chargerPolice(cle); }, [polices]);
	const choisie = polices.find(({ cle }) => cle === valeur)?.nom ?? valeur;
	return (
		<div className="ligne-menu">
			<span className="discret">{fr(T.POLICE)}</span>
			<Menu nom={T.POLICE} texte={choisie} sections={[{ unSeul: true, entrees: polices.map(({ cle, nom }) => ({ cle, texte: nom, coche: cle === valeur, avant: <span className="dessin-police" style={{ fontFamily: `"${cle}"` }} aria-hidden>Ag</span>, faire: () => quand(cle) })) }]} />
		</div>
	);
}
