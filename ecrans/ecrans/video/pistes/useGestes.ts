// Les outils qui agissent sur le morceau choisi : les boutons au-dessus des pistes et leurs touches.
import { chezLesVoisines, garderClavier } from '../../../composants/clavier.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import { GESTES } from '../../../textes/musique.ts';
import type { MusiqueVideo } from '../musique/useMusique.ts';
import { couper, dupliquer, supprimer, type Cadre } from './montage.ts';
import type { GestesMontage } from './Outils.tsx';

export function useGestes({ choisi, posees, faire }: MusiqueVideo, cadre: Cadre, instant: () => number): GestesMontage {
	/** Le morceau qui a le clavier, sinon le choisi : une touche n'agit jamais sur un autre que celui qu'on voit entouré. */
	const vise = (): Id | null => (document.activeElement as HTMLElement | null)?.dataset.partie ?? choisi;
	const agir = (geste: (id: Id) => void) => () => { const id = vise(); if (id !== null) geste(id); };
	return {
		couper: agir((id) => { faire('couper', couper(posees, id, instant(), cadre)); }),
		dupliquer: agir((id) => { faire('ajouter', dupliquer(posees, id, instant(), cadre)); }),
		supprimer: agir((id) => {
			const morceau = document.querySelector(`[data-partie="${CSS.escape(id)}"]`)?.closest('.morceau');
			const autres = [...document.querySelectorAll<HTMLElement>('.pistes-musique .morceau-corps')].filter((corps) => !morceau?.contains(corps));
			// Avant de retirer : une fois le morceau parti, le volet qui change de vue prendrait le clavier.
			if (morceau) garderClavier(morceau, [...chezLesVoisines(morceau, '.morceau-corps'), ...autres, document.querySelector<HTMLElement>('.onglets [role="tab"]')])();
			faire('retirer', supprimer(posees, id), GESTES.retirer);
		}),
	};
}
