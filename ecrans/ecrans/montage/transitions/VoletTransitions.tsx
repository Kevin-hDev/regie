// Le volet Transitions : par famille, chacune posée d'un clic sur la coupe la plus proche du trait de lecture.
import { useState } from 'react';
import { Recherche } from '../../../composants/Champ.tsx';
import { Message } from '../../../composants/Zone.tsx';
import { FAMILLES, TABLE } from '../../../montage/transitions/table.ts';
import type { SorteTransition } from '../../../plateforme/contrat/SorteTransition.ts';
import { contient, fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/transitions.ts';
import type { EtatMontage } from '../useMontage.ts';
import { poserSurCoupe, SORTES_TRANSITION } from './transitions.ts';
import { Vignette } from './Vignette.tsx';
import './transitions.css';

export function VoletTransitions({ montage, instant }: { montage: EtatMontage; instant: () => number }) {
	const { vu: { montage: ecrit, lecture_seule: fige } } = montage;
	const [mots, setMots] = useState('');
	const seul = ecrit.plans.length < 2;
	const poser = (sorte: SorteTransition) => {
		const voulu = poserSurCoupe(montage.actuel().montage, instant(), sorte);
		if (voulu === null) return;
		montage.faire('transition', voulu.changements);
		montage.choisir(voulu.choisi);
	};
	const trouvees = SORTES_TRANSITION.filter((sorte) => mots === '' || contient(T.NOMS_TRANSITIONS[sorte], mots));
	return (
		<div className="panneau">
			<Recherche nom={T.RECHERCHER_UNE} valeur={mots} quand={setMots} />
			{seul && <p className="discret">{fr(T.DEUX_PLANS)}</p>}
			<div className="defile">
				{trouvees.length === 0 && <Message texte={T.RIEN_DE_CE_NOM} />}
				{FAMILLES.map((famille) => {
					const siennes = trouvees.filter((sorte) => TABLE[sorte].famille === famille);
					return siennes.length > 0 && (
						<section key={famille} className="famille-passages">
							<h3 className="petit">{fr(T.NOMS_FAMILLES[famille])}</h3>
							<div className="grille-passages">
								{siennes.map((sorte) => <Vignette key={sorte} sorte={sorte} fige={seul || fige} poser={poser} />)}
							</div>
						</section>
					);
				})}
			</div>
		</div>
	);
}
