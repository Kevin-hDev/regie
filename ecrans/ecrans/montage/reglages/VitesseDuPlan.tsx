// La vitesse d'un plan. Le passage du fichier reste le même : c'est la durée dans le montage qui change.
import { Capsule } from '../../../composants/Capsule.tsx';
import { Curseur } from '../../../composants/Curseur.tsx';
import { Interrupteur } from '../../../composants/Interrupteur.tsx';
import { VITESSE_PLAN_MAX, VITESSE_PLAN_MIN } from '../../../plateforme/contrat/bornes.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { fois, VITESSE } from '../../../textes/musique.ts';
import * as T from '../../../textes/transitions.ts';
import { reglerPlan } from './regler.ts';
import type { Reglages } from './useReglages.ts';

const PAS_VITESSE = 0.05;
const COURANTES = [0.5, 1, 1.5, 2];
const aVitesse = (vitesse: number) => ({ vitesse: avant, duree_s }: Plan) => ({ vitesse, duree_s: (duree_s * avant) / vitesse });

export function VitesseDuPlan({ plan: { id, vitesse, garder_hauteur }, fige, reglages }: { plan: Plan; fige: boolean; reglages: Reglages }) {
	return (
		<fieldset disabled={fige}>
			<Curseur nom={VITESSE} valeur={vitesse} min={VITESSE_PLAN_MIN} max={VITESSE_PLAN_MAX} pas={PAS_VITESSE} texte={fois(vitesse)} quand={(voulue) => reglages.essayer('vitesse', reglerPlan(id, aVitesse(Math.round(voulue * 100) / 100)))} />
			<Capsule nom={T.VITESSES} choix={COURANTES.map((une) => ({ valeur: String(une), texte: fois(une) }))} valeur={COURANTES.includes(vitesse) ? String(vitesse) : null} quand={(une) => reglages.faire('vitesse', reglerPlan(id, aVitesse(Number(une))))} pleine />
			<Interrupteur nom={T.HAUTEUR_VOIX} valeur={garder_hauteur} quand={(garder) => reglages.faire('hauteur', reglerPlan(id, () => ({ garder_hauteur: garder })))} />
		</fieldset>
	);
}
