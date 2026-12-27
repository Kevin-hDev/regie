import { lieu } from '../langue/dire.ts';
import { ArrowDown, ArrowUp } from 'lucide-react';
import type { ReactNode } from 'react';
import { fr } from '../textes/francais.ts';
import { useMorceaux } from './useMorceaux.ts';
import './tableau.css';

export type Colonne<Ligne> = {
	cle: string; titre: string; rendu: (ligne: Ligne) => ReactNode;
	/** La valeur qui trie. null passe toujours en dernier, dans les deux sens. */
	tri?: (ligne: Ligne) => number | string | null;
	nombre?: boolean;
};
export type Tri = { colonne: string; descendant: boolean };

export function trier<Ligne>(lignes: Ligne[], colonnes: Colonne<Ligne>[], { colonne, descendant }: Tri): Ligne[] {
	const valeurDe = colonnes.find(({ cle }) => cle === colonne)?.tri;
	if (valeurDe === undefined) return lignes;
	const sens = descendant ? -1 : 1;
	return [...lignes].sort((a, b) => {
		const [x, y] = [valeurDe(a), valeurDe(b)];
		if (x === null || y === null) return Number(x === null) - Number(y === null);
		return sens * (typeof x === 'string' && typeof y === 'string' ? x.localeCompare(y, lieu()) : Number(x) - Number(y));
	});
}

type Props<Ligne> = { nom: string; lignes: Ligne[]; colonnes: Colonne<Ligne>[]; cle: (ligne: Ligne) => string; triPar?: Tri; quandTri?: (tri: Tri) => void };

/** Un tableau dont les colonnes se trient d'un clic sur leur titre. La première colonne reste en vue quand on défile de côté. */
export function Tableau<Ligne>({ nom, lignes, colonnes, cle, triPar, quandTri }: Props<Ligne>) {
	const rangees = triPar ? trier(lignes, colonnes, triPar) : lignes;
	const { visibles, reste, fin } = useMorceaux(rangees.length, JSON.stringify(triPar));
	return (
		<div className="tableau defile" role="region" aria-label={fr(nom)} tabIndex={0}>
			<table>
				<thead>
					<tr>
						{colonnes.map((colonne) => {
							const actif = triPar?.colonne === colonne.cle;
							const Sens = actif && triPar.descendant ? ArrowDown : ArrowUp;
							return (
								<th key={colonne.cle} scope="col" data-nombre={colonne.nombre} aria-sort={actif ? (triPar.descendant ? 'descending' : 'ascending') : undefined}>
									{colonne.tri && quandTri
										? <button type="button" onClick={() => quandTri({ colonne: colonne.cle, descendant: actif ? !triPar.descendant : Boolean(colonne.nombre) })}>{fr(colonne.titre)}<Sens className="icone petite" data-actif={actif} aria-hidden /></button>
										: fr(colonne.titre)}
								</th>
							);
						})}
					</tr>
				</thead>
				<tbody>
					{rangees.slice(0, visibles).map((ligne) => (
						<tr key={cle(ligne)}>
							{colonnes.map((colonne, rang) => (rang === 0 ? <th key={colonne.cle} scope="row">{colonne.rendu(ligne)}</th> : <td key={colonne.cle} data-nombre={colonne.nombre}>{colonne.rendu(ligne)}</td>))}
						</tr>
					))}
				</tbody>
			</table>
			{reste && <div key={visibles} ref={fin} aria-hidden className="fin-de-liste" />}
		</div>
	);
}
