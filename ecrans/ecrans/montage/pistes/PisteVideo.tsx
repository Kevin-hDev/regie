// La piste des plans, bout à bout. Un plan se tire à sa nouvelle place dans la suite ; ses bouts le raccourcissent.
import { Volume2, VolumeX } from 'lucide-react';
import { useMemo, useRef, useState, type PointerEvent } from 'react';
import { BoutonIcone } from '../../../composants/Bouton.tsx';
import { Piste, balayer, instantSous, partDe } from '../../../lecteur/Pistes.tsx';
import { mediaDe, planA } from '../../../montage/temps.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Plan } from '../../../plateforme/contrat/Plan.ts';
import { INTROUVABLE } from '../../../textes/montage.ts';
import { sonDe } from '../../../textes/pistesMontage.ts';
import { VIDEO } from '../../../textes/video.ts';
import { SEUIL_COLLE_PX } from '../../video/pistes/PistesMusique.tsx';
import { useGlisser } from '../../video/pistes/useGlisser.ts';
import { introuvable } from '../introuvable.ts';
import { MarquesTransition } from '../transitions/MarquesTransition.tsx';
import { FILM } from './cerner.ts';
import { Etroits } from './Etroits.tsx';
import { cibles, type Cible } from './gestes.ts';
import { GESTES_PLAN, tirerPlan, type PrisePlan, type TiragePlan } from './glisserPlan.ts';
import { peindrePlans } from './peindrePlans.ts';
import { PlanSurPiste } from './PlanSurPiste.tsx';
import { Toile } from './Toile.tsx';
import type { VuePistes } from './PistesMontage.tsx';

/** `coupeS` : là où se posera l'image qu'on apporte. */
export function PisteVideo({ montage, lecteur, zoom, groupe, ecartS: ecartGroupeS, montres, reserve, poses, retrouver, coupeS }: VuePistes & { retrouver: (media: Id) => void; coupeS: number | null }) {
	const { vu: { montage: ecrit, medias, lecture_seule: fige }, base, choisi, choisir, aimant } = montage;
	const zone = useRef<HTMLDivElement>(null);
	const dernier = useRef<TiragePlan | null>(null);
	/** Où est le plan qu'on déplace, pendant que les autres lui font une place. */
	const [ecartS, setEcartS] = useState(0);
	const { tire, prendre: prendreUn, ecouteurs } = useGlisser<{ id: Id; prise: PrisePlan }>(zone, {
		bouger: ({ id, prise }, dx) => {
			// Retiré ailleurs, il n'y a plus rien à tirer.
			if (!base.montage.plans.some((plan) => plan.id === id)) return false;
			const ici = dx / zoom.pxParS;
			const sons = cibles(base.montage).flatMap(({ genre, debutS, finS }) => (genre === 'son' ? [debutS, finS] : []));
			dernier.current = { id, prise, ecartS: ici, aimants: [lecteur.instant(), ...sons], seuilS: aimant ? SEUIL_COLLE_PX / zoom.pxParS : 0 };
			montage.essayer(tirerPlan(base.montage, dernier.current));
			setEcartS(ici);
			return true;
		},
		oublier: montage.abandonner,
		lacher: ({ id, prise }) => {
			if (dernier.current === null) return;
			choisir(id);
			// Refait sur le montage du moment : ce qui a changé ailleurs pendant le geste reste.
			montage.faire(GESTES_PLAN[prise], tirerPlan(montage.actuel().montage, dernier.current));
		},
	}, zoom.cadre);
	const prendre = (evenement: PointerEvent, { id }: Plan, prise: PrisePlan) => {
		// Au doigt, un plan pas encore choisi laisse défiler les pistes : on le touche d'abord, on le tire ensuite.
		if (evenement.pointerType === 'touch' && choisi !== id) return;
		dernier.current = null;
		prendreUn(evenement, { id, prise });
	};

	const tenu = tire?.prise === 'corps' ? tire.id : null;
	const groupeTenu = ecartGroupeS !== null;
	/** Ceux qui suivent la main. Tous choisis, ils n'ont nulle part où passer : ils restent en place. */
	const enMain = useMemo((): ReadonlySet<Id> => (tenu !== null ? new Set([tenu]) : groupeTenu && base.montage.plans.some(({ id }) => !groupe.has(id)) ? groupe : new Set()), [tenu, groupeTenu, groupe, base]);
	const plans = useMemo(() => poses.filter((pose): pose is Extract<Cible, { genre: 'plan' }> => pose.genre === 'plan'), [poses]);
	const peindre = useMemo(() => peindrePlans(plans.filter(({ id }) => !enMain.has(id)), reserve.imagesDe), [plans, enMain, reserve.imagesDe]);
	const decaleS = ecartGroupeS ?? ecartS;
	const enLAir = enMain.size === 0 ? [] : cibles(base.montage).flatMap((un) => (un.genre === 'plan' && enMain.has(un.id) ? [{ plan: un.plan, debutS: un.debutS + decaleS, finS: un.finS + decaleS }] : []));
	return (
		<div ref={zone} className="piste-video" data-glisse={tenu !== null || undefined} {...ecouteurs}>
			<Piste nom={VIDEO} className="film" data-rangee={FILM} commande={<BoutonIcone icone={ecrit.plans_muets ? VolumeX : Volume2} nom={sonDe(VIDEO, ecrit.plans_muets)} aria-pressed={ecrit.plans_muets} disabled={fige} onClick={() => montage.faire('silence', [{ quoi: 'plans_muets', muets: !ecrit.plans_muets }])} />}>
				<Toile vue={zoom.vue} porteeS={zoom.porteeS} peindre={peindre} suivre={reserve.suivre} />
				{/* Un plan trop étroit pour porter un bouton se choisit d'ici. */}
				<div className="balayage" {...balayer(lecteur, zoom.porteeS)} onClick={(evenement) => choisir(planA(ecrit, instantSous(evenement, zoom.porteeS))?.plan.id ?? null)} />
				{plans.filter(({ id }) => montres.has(id)).map(({ id, plan, debutS, finS }) => {
					const media = mediaDe(ecrit, plan.media);
					const manque = introuvable(medias[plan.media]);
					return (
						<PlanSurPiste key={id} plan={plan} nom={media?.nom ?? INTROUVABLE} debutS={debutS} finS={finS} porteeS={zoom.porteeS} choisi={choisi === id || groupe.has(id)} tenu={enMain.has(id)} manque={manque}
							choisir={() => choisir(id)} prendre={fige || groupe.has(id) ? undefined : prendre} retrouver={manque && !fige && media?.origine.type === 'fichier' ? () => retrouver(plan.media) : undefined} />
					);
				})}
				<Etroits parmi={plans} groupe={groupe} montres={montres} zoom={zoom} />
				{enLAir.length > 0 && <Toile className="tenue" vue={zoom.vue} porteeS={zoom.porteeS} peindre={peindrePlans(enLAir, reserve.imagesDe)} suivre={reserve.suivre} />}
				<MarquesTransition montage={ecrit} porteeS={zoom.porteeS} choisi={choisi} choisir={choisir} />
				{coupeS !== null && <span className="coupe-visee" style={{ left: partDe(coupeS, zoom.porteeS) }} aria-hidden />}
			</Piste>
		</div>
	);
}
