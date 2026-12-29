// Un plan sur la piste Vidéo : son nom, ses fondus, et de quoi l'attraper. Ses images sont peintes dessous.
import { TriangleAlert, VolumeX } from 'lucide-react';
import type { PointerEvent } from 'react';
import { Bouton } from '../../../composants/Bouton.tsx';
import { virgules } from '../../../langue/ponctuation.ts';
import { partDe } from '../../../lecteur/Pistes.tsx';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { fr } from '../../../textes/francais.ts';
import { INTROUVABLE, RETROUVER } from '../../../textes/montage.ts';
import { etendue } from '../../../textes/musique.ts';
import * as T from '../../../textes/pistesMontage.ts';
import { horloge } from '../../../textes/temps.ts';
import { Fondus } from '../../video/pistes/Fondus.tsx';
import { LigneVolume } from '../../video/pistes/LigneVolume.tsx';
import type { PrisePlan } from './glisserPlan.ts';

type Props = {
	plan: Plan; nom: string; debutS: number; finS: number; porteeS: number; choisi: boolean; /** On le tient : il suit la souris. */ tenu: boolean; manque: boolean;
	choisir: (plan: Plan) => void; /** Absent : le montage se regarde seulement. */ prendre?: (evenement: PointerEvent, plan: Plan, prise: PrisePlan) => void; /** Son fichier manque, et peut se redonner. */ retrouver?: (plan: Plan) => void;
};

export function PlanSurPiste({ plan, nom, debutS, finS, porteeS, choisi, tenu, manque, choisir, prendre, retrouver }: Props) {
	const longueur = finS - debutS;
	const part = (secondes: number) => (secondes / longueur) * 100;
	const bout = (prise: PrisePlan) => <span className="bout" data-bout={prise} aria-hidden onPointerDown={(evenement) => { evenement.stopPropagation(); prendre?.(evenement, plan, prise); }} />;
	const dit = virgules([etendue(nom, horloge(debutS, { dixieme: true }), horloge(finS, { dixieme: true })), ...(plan.muet ? [T.SON_COUPE] : []), ...(manque ? [INTROUVABLE] : [])]);
	return (
		<div className="morceau plan" data-choisi={choisi || undefined} data-absent={manque || undefined} data-tenu={tenu || undefined} style={{ left: partDe(debutS, porteeS), width: partDe(longueur, porteeS) }}>
			<button type="button" className="morceau-corps" data-partie={plan.id} aria-pressed={choisi} aria-label={fr(dit)} onClick={() => choisir(plan)} onPointerDown={(evenement) => prendre?.(evenement, plan, 'corps')}>
				<Fondus debut={part(plan.fondu_debut_s)} fin={part(plan.fondu_fin_s)} />
				<span className="morceau-nom" aria-hidden>{manque && <TriangleAlert className="icone petite" />}{plan.muet && <VolumeX className="icone petite" />}<span className="coupe">{nom}</span></span>
			</button>
			{retrouver && <Bouton className="retrouver" onClick={() => retrouver(plan)}>{RETROUVER}</Bouton>}
			{choisi && prendre && <>{bout('debut')}{bout('fin')}</>}
			{typeof plan.volume !== 'number' && <LigneVolume points={plan.volume} debutS={debutS} dureeS={longueur} />}
		</div>
	);
}
