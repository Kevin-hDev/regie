// Les outils qui agissent sur le morceau choisi : les boutons au-dessus des pistes et leurs touches.
import { chezLesVoisines, garderClavier } from '../../../composants/clavier.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { GESTES } from '../../../textes/musique.ts';
import type { MusiqueVideo } from '../musique/useMusique.ts';
import { couper, dupliquer, nouvelId, supprimer, type Cadre } from './montage.ts';
import type { GestesMontage } from './Outils.tsx';

export function useGestes({ choisi, faire }: MusiqueVideo, cadre: Cadre, instant: () => number): GestesMontage {
	/** Le morceau qui a le clavier, sinon le choisi : une touche n'agit jamais sur un autre que celui qu'on voit entouré. */
	const vise = (): Id | null => (document.activeElement as HTMLElement | null)?.dataset.partie ?? choisi;
	const agir = (geste: (id: Id, ici: number, neuf: Id) => void) => () => { const id = vise(); if (id !== null) geste(id, instant(), nouvelId()); };
	return {
		couper: agir((id, ici, neuf) => { faire('couper', (avant) => couper(avant, id, ici, cadre, neuf)); }),
		dupliquer: agir((id, ici, neuf) => { faire('ajouter', (avant) => dupliquer(avant, id, ici, cadre, neuf)); }),
		supprimer: agir((id) => {
			const morceau = document.querySelector(`[data-partie="${CSS.escape(id)}"]`)?.closest('.morceau');
			const autres = [...document.querySelectorAll<HTMLElement>('.pistes-musique .morceau-corps')].filter((corps) => !morceau?.contains(corps));
			// Avant de retirer : une fois le morceau parti, le volet qui change de vue prendrait le clavier.
			if (morceau) garderClavier(morceau, [...chezLesVoisines(morceau, '.morceau-corps'), ...autres, document.querySelector<HTMLElement>('.onglets [role="tab"]')])();
			faire('retirer', (avant) => supprimer(avant, id), GESTES.retirer);
		}),
	};
}
