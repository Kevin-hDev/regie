// En haut de « À trier » : choisir un dossier, cocher, puis classer ce qui est coché. Rien ne se classe sans avoir été coché.
import { Case } from '../../composants/Case.tsx';
import { Menu, type Section } from '../../composants/Menu.tsx';
import { deuxPoints } from '../../langue/ponctuation.ts';
import type { ListeEtapes } from '../../plateforme/contrat/ListeEtapes.ts';
import { fr } from '../../textes/francais.ts';
import { ACTIONS, COCHER, FILTRE_DOSSIER, TOUS_LES_SOUS_DOSSIERS, TOUT_CHOISIR, choisies } from '../../textes/videos.ts';
import { Classer, type Classement } from './Classer.tsx';
import { cheminDe, finDuChemin } from './dossiers.ts';

type Props = { ids: string[]; selection: Set<string>; choisir: (selection: Set<string>) => void; dossier: string | null; dossiers: Section[]; listes: ListeEtapes[]; classement: Classement };

export function ATrier({ ids, selection, choisir, dossier, dossiers, listes, classement }: Props) {
	const rien = selection.size === 0;
	const ici = dossier === null ? TOUS_LES_SOUS_DOSSIERS : finDuChemin(cheminDe(dossier)) || dossiers.flatMap(({ entrees }) => entrees).find(({ cle }) => cle === dossier)?.texte;
	return (
		<div className="a-trier">
			<div>
				<Case nom={TOUT_CHOISIR} nommee coche={rien ? false : selection.size === ids.length || 'mixte'} quand={(tout) => choisir(new Set(tout ? ids : []))} />
				{dossiers.length > 0 && <Menu nom={FILTRE_DOSSIER} texte={deuxPoints(FILTRE_DOSSIER, ici ?? '')} sections={dossiers} />}
				<p className={rien ? 'discret' : undefined} aria-live="polite">{fr(rien ? COCHER : choisies(selection.size))}</p>
			</div>
			{/* Grisé tant que rien n'est coché : on voit à quoi servent les cases, et la liste ne saute pas à la première. La clé le refait quand tout est classé, ce qui rend le clavier à la liste. */}
			<Classer key={String(rien)} nom={ACTIONS} ids={[...selection]} listes={listes} classement={classement} />
		</div>
	);
}
