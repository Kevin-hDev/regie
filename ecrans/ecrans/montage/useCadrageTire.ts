// Cadrer en tirant sur l'image : le plan qu'elle montre, et le geste, montré pendant qu'il dure puis envoyé une fois.
import { useRef, useSyncExternalStore, type PointerEvent } from 'react';
import type { Taille } from '../../montage/cadrage.ts';
import type { Point } from '../../montage/cadrer.ts';
import { mediaDe, planA } from '../../montage/temps.ts';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import type { CadragePlan } from '../../plateforme/contrat/CadragePlan.ts';
import { useGlisser } from '../video/pistes/useGlisser.ts';
import { reglerCadrage, type Calcul } from './reglages/regler.ts';
import type { EtatMontage } from './useMontage.ts';

/** Ce que devient le cadrage quand le pointeur a fait `delta` pixels, dans une zone de cette taille. */
type Vers = (delta: Point, zone: DOMRect) => (cadrage: CadragePlan) => Partial<CadragePlan>;

export function useCadrageTire(montage: EtatMontage, lecteur: LecteurMontage) {
	const { montage: ecrit } = montage.vu;
	const zone = useRef<HTMLDivElement>(null);
	const voulu = useRef<Calcul>(() => []);
	// Au bout du montage, le lecteur garde la dernière image.
	const sous = useSyncExternalStore(lecteur.suivre, () => planA(ecrit, Math.min(lecteur.instant(), lecteur.dureeS - lecteur.imageS / 2))?.plan.id ?? null);
	const plan = ecrit.plans.find(({ id }) => id === sous) ?? null;
	const mesures = plan === null ? undefined : mediaDe(ecrit, plan.media)?.mesures;
	const source: Taille | null = mesures?.largeur && mesures.hauteur ? { l: mesures.largeur, h: mesures.hauteur } : null;
	const glisse = useGlisser<{ id: string; y: number; vers: Vers }>(zone, {
		bouger: ({ id, y, vers }, dx, yIci) => {
			if (zone.current === null || !montage.actuel().montage.plans.some((un) => un.id === id)) return false;
			voulu.current = reglerCadrage(id, vers([dx, yIci - y], zone.current.getBoundingClientRect()));
			montage.essayer(voulu.current(montage.base.montage));
			return true;
		},
		oublier: montage.abandonner,
		lacher: () => montage.faire('cadrer', voulu.current(montage.actuel().montage)),
	});
	return {
		zone, /** Celui qu'on voit. */ plan, source, tire: glisse.tire !== null, ecouteurs: glisse.ecouteurs,
		prendre: (evenement: PointerEvent, id: string, vers: Vers) => glisse.prendre(evenement, { id, y: evenement.clientY, vers }),
	};
}
