// Les pistes d'une sorte de sons (voix, musique ou bruitages) : celles de l'écran Musique, sur le temps du montage.
import { useMemo, useState } from 'react';
import { useAvis } from '../../../composants/Avis.tsx';
import { Piste, instantSous, partDe } from '../../../lecteur/Pistes.tsx';
import { ecart } from '../../../montage/ecart.ts';
import { mediaDe } from '../../../montage/temps.ts';
import type { Partie } from '../../../plateforme/contrat/Partie.ts';
import type { PisteMontage } from '../../../plateforme/contrat/PisteMontage.ts';
import { PISTES_SONS, REFUS, sonDe } from '../../../textes/pistesMontage.ts';
import { etendueDe, type Calcul } from '../../video/pistes/montage.ts';
import { PistesMusique, type EtatSons } from '../../video/pistes/PistesMusique.tsx';
import { introuvable } from '../introuvable.ts';
import { Etroits } from './Etroits.tsx';
import { cibles } from './gestes.ts';
import type { Place } from './ouPoser.ts';
import { peindreSons } from './peindreSons.ts';
import type { VuePistes } from './PistesMontage.tsx';
import { cadreDe, pistesDe, surLesSons, type CadreSons } from './sonsDe.ts';
import { Toile } from './Toile.tsx';

type SortePistes = keyof typeof PISTES_SONS;
type PropsFond = Pick<VuePistes, 'zoom' | 'reserve'> & { parties: Partie[]; cadre: CadreSons };
function Fond({ parties, cadre, zoom: { vue, porteeS }, reserve: { niveauxDe, suivre } }: PropsFond) {
	const peindre = useMemo(() => peindreSons(parties.map((son) => { const { debut, fin } = etendueDe(son, cadre); return { son, debutS: debut, finS: fin }; }), niveauxDe), [parties, cadre, niveauxDe]);
	return <Toile vue={vue} porteeS={porteeS} peindre={peindre} suivre={suivre} />;
}

/** `apporte` : le son qu'on amène depuis un volet, là où il se poserait. */
export function PistesSons({ sorte, montage, lecteur, zoom, groupe, ecartS, montres, reserve, poses, apporte }: VuePistes & { sorte: SortePistes; apporte: Place | null }) {
	const { vu: { montage: ecrit, medias, lecture_seule: fige }, base, choisi, choisir, aimant } = montage;
	const dire = useAvis();
	const posees = useMemo(() => pistesDe(base.montage, sorte), [base, sorte]);
	const cadre = useMemo(() => cadreDe(base.montage, sorte), [base, sorte]);
	/** Celles du geste en cours : une piste qu'il vide garde sa rangée, sinon tout remonterait sous le doigt. */
	const [tenues, tenir] = useState<PisteMontage[] | null>(null);
	const ici = pistesDe(ecrit, sorte);
	const pistes = tenues ?? (ecartS === null ? ici : [...posees.map((avant) => ici.find(({ id }) => id === avant.id) ?? { ...avant, parties: [] }), ...ici.filter(({ id }) => !posees.some((avant) => avant.id === id))]);
	const aimants = useMemo(() => cibles(base.montage).flatMap((cible) => (cible.genre === 'son' && cible.sorte === sorte ? [] : [cible.debutS, cible.finS])), [base, sorte]);
	const place = apporte?.son?.sorte === sorte ? apporte.son : null;
	const fantome = place && <span className="a-poser-ici" style={{ left: partDe(apporte!.instantS, zoom.porteeS), width: partDe(place.finS - apporte!.instantS, zoom.porteeS) }} aria-hidden />;

	const essayer = (_geste: unknown, calcul: Calcul<PisteMontage>) => {
		const apres = calcul(posees);
		// Refusé en chemin, le dernier état permis reste sous la main ; le refus se dit en lâchant.
		if (typeof apres === 'string') return;
		tenir(apres.pistes);
		montage.essayer(ecart(posees, apres.pistes));
	};
	const faire: EtatSons<PisteMontage>['faire'] = (geste, calcul) => {
		const fait = surLesSons(montage.actuel().montage, sorte, calcul);
		tenir(null);
		if (typeof fait === 'string') { montage.abandonner(); return dire(REFUS[fait], { erreur: true }); }
		montage.faire(geste, fait.changements);
		choisir(fait.choisi);
	};
	const musique: EtatSons<PisteMontage> = {
		pistes, posees, choisi, choisir, essayer, faire,
		abandonner: () => { tenir(null); montage.abandonner(); },
		lacher: () => { tenir(null); montage.faire('volume'); },
		titreDe: (morceau) => (introuvable(medias[morceau]) ? null : mediaDe(ecrit, morceau)?.nom ?? null),
	};
	const nom = PISTES_SONS[sorte];
	return (
		<>
			{pistes.length > 0 && (
				<PistesMusique musique={musique} cadre={cadre} lecteur={lecteur} montrer={choisir} vue={{
					porteeS: zoom.porteeS, cadre: zoom.cadre, aimants: aimant ? aimants : null, fige, montres, groupe, classe: `sons ${sorte}`, pistesMax: cadre.pistesMax,
					nomDe: nom, sonDe: (rang, coupee) => sonDe(nom(rang, pistes.length), coupee),
					fond: ({ id, parties }) => <><Fond parties={parties} cadre={cadre} zoom={zoom} reserve={reserve} /><Etroits parmi={groupe.size === 0 ? [] : poses.filter((pose) => pose.genre === 'son' && pose.piste === id)} groupe={groupe} montres={montres} zoom={zoom} />{place?.piste === id && fantome}</>,
					surVide: (evenement, { id: piste }) => {
						const t = instantSous(evenement, zoom.porteeS);
						choisir(poses.find((pose) => pose.genre === 'son' && pose.piste === piste && t >= pose.debutS && t < pose.finS)?.id ?? null);
					},
				}} />
			)}
			{place?.piste === null && <Piste nom={nom(pistes.length + 1, pistes.length + 1)} className={`sons ${sorte}`}>{fantome}</Piste>}
		</>
	);
}
