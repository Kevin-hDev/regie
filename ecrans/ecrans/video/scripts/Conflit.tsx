// Les deux versions côte à côte. Rien n'est écrit tant qu'une n'est pas choisie.
import { Bouton } from '../../../composants/Bouton.tsx';
import { Bandeau } from '../../../composants/Zone.tsx';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/scripts.ts';

export function Conflit({ mienne, disque, garder, prendre }: { mienne: string; disque: string; garder: () => void; prendre: () => void }) {
	return (
		<div className="conflit">
			<Bandeau texte={T.CONFLIT} />
			{([[T.LA_MIENNE, mienne, T.GARDER_LA_MIENNE, garder], [T.DU_DISQUE, disque, T.PRENDRE_DU_DISQUE, prendre]] as const).map(([titre, contenu, geste, faire]) => (
				<section key={titre} aria-label={fr(titre)}>
					<h3>{fr(titre)}</h3>
					{/* Du texte, rien d'autre : React l'échappe. */}
					<pre className="defile texte-libre" tabIndex={0}>{contenu}</pre>
					<Bouton onClick={faire}>{geste}</Bouton>
				</section>
			))}
		</div>
	);
}
