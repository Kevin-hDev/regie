// Les réglages de la transition choisie : sa sorte, sa durée, la même partout, ou rien.
import { Trash2 } from 'lucide-react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Menu } from '../../../composants/Menu.tsx';
import { TRANSITION_MAX_S, TRANSITION_MIN_S } from '../../../plateforme/contrat/bornes.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Transition } from '../../../plateforme/contrat/Transition.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/transitions.ts';
import { secondes } from '../../video/musique/CurseursSon.tsx';
import { dureeTransition } from '../../../montage/temps.ts';
import { FAMILLES, TABLE } from '../../../montage/transitions/table.ts';
import type { Reglages } from '../reglages/useReglages.ts';
import type { EtatMontage } from '../useMontage.ts';
import { mettrePartout, PAS_TRANSITION_S, poserTransition, SORTES_TRANSITION, type CibleTransition } from './transitions.ts';

type Props = { montage: EtatMontage; cible: CibleTransition; fige: boolean; reglages: Reglages };
export function ReglagesTransition({ montage, cible: { plan, rang }, fige, reglages }: Props) {
	const transition = plan.transition!;
	const ecrit = montage.vu.montage;
	const effective = dureeTransition(ecrit, rang);
	const change = (voulu: Partial<Transition>) => ({ plans }: Montage) => {
		const avant = plans.find(({ id }) => id === plan.id);
		return avant?.transition == null ? [] : [poserTransition(avant, { ...avant.transition, ...voulu })];
	};
	const retirer = () => {
		montage.choisir(plan.id);
		montage.faire('retirer', [poserTransition(plan, null)]);
	};
	return (
		<fieldset disabled={fige}>
			<div className="ligne-menu">
				<span className="discret">{fr(T.SORTE)}</span>
				<Menu nom={T.SORTE} texte={T.NOMS_TRANSITIONS[transition.sorte]} sections={FAMILLES.map((famille) => ({ titre: T.NOMS_FAMILLES[famille], unSeul: true, entrees: SORTES_TRANSITION.filter((sorte) => TABLE[sorte].famille === famille).map((sorte) => ({ cle: sorte, texte: T.NOMS_TRANSITIONS[sorte], coche: sorte === transition.sorte, faire: () => reglages.faire('transition', change({ sorte })) })) }))} />
			</div>
			<Curseur nom={T.DUREE} valeur={transition.duree_s} min={TRANSITION_MIN_S} max={TRANSITION_MAX_S} pas={PAS_TRANSITION_S} texte={secondes(transition.duree_s)} quand={(valeur) => reglages.essayer('transition', change({ duree_s: Math.round(valeur * 10) / 10 }))} />
			{effective < transition.duree_s && <p className="discret">{fr(T.plusCourte(secondes(effective), ecrit.plans[rang + 1].duree_s <= plan.duree_s))}</p>}
			<div className="boutons-ligne">
				<Bouton onClick={() => reglages.faire('transition', ({ plans }) => mettrePartout({ ...ecrit, plans }, transition))}>{T.METTRE_PARTOUT}</Bouton>
				<Bouton icone={Trash2} onClick={retirer}>{T.RETIRER_TRANSITION}</Bouton>
			</div>
		</fieldset>
	);
}
