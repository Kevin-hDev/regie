// Un réglage à choisir dans une liste : son nom, sa valeur dans un menu, et ce qu'il faut en savoir.
import { Menu } from '../../composants/Menu.tsx';
import { fr } from '../../textes/francais.ts';

type Props<V> = { nom: string; valeur: V; choix: [V, string][]; /** Écrit une valeur absente de la liste : une IA peut en poser une autre. */ autre?: (valeur: V) => string; aide?: string; quand: (valeur: V) => void };

export function ChoixReglage<V extends string | number | null>({ nom, valeur, choix, autre = String, aide, quand }: Props<V>) {
	return (
		<div className="choix-reglage">
			<span aria-hidden>{fr(nom)}</span>
			<Menu nom={nom} texte={choix.find(([une]) => une === valeur)?.[1] ?? autre(valeur)} sections={[{ unSeul: true, entrees: choix.map(([une, texte]) => ({ cle: String(une), texte, coche: une === valeur, faire: () => { if (une !== valeur) quand(une); } })) }]} />
			{aide && <p className="discret petit">{fr(aide)}</p>}
		</div>
	);
}
