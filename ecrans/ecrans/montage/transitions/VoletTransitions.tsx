// Le volet Transitions : six sortes, chacune posée d'un clic sur la coupe la plus proche du trait de lecture.
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/transitions.ts';
import type { EtatMontage } from '../useMontage.ts';
import { poserSurCoupe, SORTES_TRANSITION } from './transitions.ts';
import './transitions.css';

export function VoletTransitions({ montage, instant }: { montage: EtatMontage; instant: () => number }) {
	const { vu: { montage: ecrit, lecture_seule: fige } } = montage;
	const seul = ecrit.plans.length < 2;
	const poser = (sorte: (typeof SORTES_TRANSITION)[number]) => {
		const voulu = poserSurCoupe(montage.actuel().montage, instant(), sorte);
		if (voulu === null) return;
		montage.faire('transition', voulu.changements);
		montage.choisir(voulu.choisi);
	};
	return (
		<div className="panneau">
			{seul && <p className="discret">{fr(T.DEUX_PLANS)}</p>}
			<div className="defile">
				<div className="grille-medias">
					{SORTES_TRANSITION.map((sorte) => (
						<button key={sorte} type="button" className="passage" data-sorte={sorte} disabled={seul || fige} onClick={() => poser(sorte)}>
							<span className="vue" aria-hidden><i /><i /></span>
							<span className="coupe">{fr(T.NOMS_TRANSITIONS[sorte])}</span>
						</button>
					))}
				</div>
			</div>
		</div>
	);
}
