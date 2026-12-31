// Le mouvement d'un plan, lent d'un bout à l'autre, et ses couleurs.
import { Capsule } from '../../../composants/Capsule.tsx';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Groupe } from '../../../composants/Groupe.tsx';
import { Bouton } from '../../../composants/Bouton.tsx';
import type { Couleurs } from '../../../plateforme/contrat/Couleurs.ts';
import type { Mouvement } from '../../../plateforme/contrat/Mouvement.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { pourCent } from '../../../textes/reglagesMontage.ts';
import * as T from '../../../textes/transitions.ts';
import { reglerPlan } from './regler.ts';
import type { Reglages } from './useReglages.ts';

type Sens = 'aucun' | 'avant' | 'arriere';
const [FORCE_DEPART, FORCE_MIN, FORCE_MAX, CENTIEME] = [1.15, 1.05, 1.5, 0.01];
const CHAMPS: [keyof Couleurs, string][] = [['lumiere', T.LUMIERE], ['contraste', T.CONTRASTE], ['saturation', T.SATURATION]];
const NEUTRES: Couleurs = { lumiere: 0, contraste: 0, saturation: 0 };

const sensDe = (mouvement: Mouvement | null): Sens => (mouvement === null ? 'aucun' : mouvement.a >= mouvement.de ? 'avant' : 'arriere');
const mouvementDe = (sens: Sens, force: number): Mouvement | null => (sens === 'aucun' ? null : sens === 'avant' ? { de: 1, a: force } : { de: force, a: 1 });

type Props = { plan: Plan; fige: boolean; reglages: Reglages; /** Amène le trait de lecture sur le plan. */ voir: () => void };
export function MouvementCouleurs({ plan: { id, mouvement, couleurs }, fige, reglages, voir }: Props) {
	const sens = sensDe(mouvement);
	const force = mouvement === null ? FORCE_DEPART : Math.max(mouvement.de, mouvement.a);
	const teinter = (champ: keyof Couleurs, valeur: number) => { voir(); reglages.essayer('couleurs', reglerPlan(id, (plan) => ({ couleurs: { ...plan.couleurs, [champ]: valeur } }))); };
	return (
		<>
			<Groupe nom={T.MOUVEMENT} memoire="montage-mouvement">
				<fieldset disabled={fige}>
					<Capsule nom={T.MOUVEMENT} choix={[{ valeur: 'aucun', texte: T.AUCUN }, { valeur: 'avant', texte: T.AVANT }, { valeur: 'arriere', texte: T.ARRIERE }]} valeur={sens} quand={(voulu) => reglages.faire('mouvement', reglerPlan(id, () => ({ mouvement: mouvementDe(voulu as Sens, force) })))} pleine />
					{sens !== 'aucun' && <Curseur nom={T.FORCE} valeur={force} min={FORCE_MIN} max={FORCE_MAX} pas={CENTIEME} texte={pourCent(force)} quand={(voulue) => { voir(); reglages.essayer('mouvement', reglerPlan(id, () => ({ mouvement: mouvementDe(sens, voulue) }))); }} />}
				</fieldset>
			</Groupe>
			<Groupe nom={T.COULEURS} memoire="montage-couleurs">
				<fieldset disabled={fige}>
					{CHAMPS.map(([champ, nom]) => <Curseur key={champ} nom={nom} valeur={couleurs[champ]} min={-1} max={1} pas={CENTIEME} texte={pourCent(couleurs[champ])} quand={(valeur) => teinter(champ, valeur)} />)}
					<div className="boutons-ligne">
						<Bouton onClick={() => reglages.faire('couleurs', reglerPlan(id, () => ({ couleurs: NEUTRES })))}>{T.REMETTRE}</Bouton>
					</div>
				</fieldset>
			</Groupe>
		</>
	);
}
