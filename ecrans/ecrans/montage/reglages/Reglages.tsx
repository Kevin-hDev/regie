// Le volet de réglages : ceux du plan ou du son choisi, les gestes communs à plusieurs, ou les réglages du montage quand rien n'est choisi.
import { AudioLines, Blend, Film, Image, Layers, Mic, Music, SlidersHorizontal } from 'lucide-react';
import { useRef, useState, type ReactNode } from 'react';
import { useRelais } from '../../../composants/clavier.ts';
import type { LecteurMontage } from '../../../montage/useLecteurMontage.ts';
import { mediaDe } from '../../../montage/temps.ts';
import { fr } from '../../../textes/francais.ts';
import * as T from '../../../textes/reglagesMontage.ts';
import { NOMS_TRANSITIONS, TRANSITION } from '../../../textes/transitions.ts';
import { cibleDe } from '../pistes/gestes.ts';
import { mediaDeCible } from '../dessus/poserDessus.ts';
import { enteteDessus, ReglagesDessus } from '../dessus/ReglagesDessus.tsx';
import { ReglagesTransition } from '../transitions/ReglagesTransition.tsx';
import type { EtatMontage } from '../useMontage.ts';
import { ReglagesGroupe } from './ReglagesGroupe.tsx';
import { ReglagesMontage } from './ReglagesMontage.tsx';
import { ReglagesPlan, type Onglet, type Recadrage } from './ReglagesPlan.tsx';
import { ReglagesSon } from './ReglagesSon.tsx';
import { useReglages } from './useReglages.ts';
import './volet.css';

const ICONES = { voix: Mic, musique: Music, bruitage: AudioLines, image: AudioLines };

export function Reglages({ montage, lecteur, recadrage, exporter }: { montage: EtatMontage; lecteur: LecteurMontage; recadrage: Recadrage; exporter: ReactNode }) {
	const { vu: { montage: ecrit, lecture_seule: fige }, choisi, choisis } = montage;
	const zone = useRef<HTMLElement>(null);
	const reglages = useReglages(montage);
	/** Gardé d'un plan à l'autre : on règle souvent la même chose sur plusieurs. */
	const [onglet, changerOnglet] = useState<Onglet>('image');
	const cible = cibleDe(ecrit, choisi);
	const media = cible === null || cible.genre === 'transition' ? undefined : mediaDe(ecrit, mediaDeCible(cible) ?? '');
	const photo = media?.genre === 'image';
	const plusieurs = choisis.size > 1;
	const [Icone, nom, sorte] = plusieurs ? [Layers, fr(T.elementsChoisis(choisis.size)), T.POUR_TOUS]
		: cible === null ? [SlidersHorizontal, fr(T.CE_MONTAGE), T.RIEN_DE_CHOISI]
		: cible.genre === 'transition' ? [Blend, fr(NOMS_TRANSITIONS[cible.plan.transition!.sorte]), TRANSITION]
		: cible.genre === 'plan' ? [photo ? Image : Film, media?.nom, photo ? T.PHOTO : T.VIDEO]
		: cible.genre !== 'son' ? enteteDessus(cible, media?.nom)
		: [ICONES[cible.sorte], media?.nom, cible.sorte === 'image' ? T.PHOTO : T.SORTES[cible.sorte]];
	const commun = { fige, reglages, instant: lecteur.instant };
	return (
		<section ref={zone} className="volet-reglages defile" aria-label={fr(T.REGLAGES)} {...useRelais(zone, 'header ~ * button')}>
			<header><Icone className="icone" aria-hidden /><div><h2 className="coupe">{nom}</h2><p className="discret">{fr(sorte)}</p></div>{exporter}</header>
			{plusieurs ? <ReglagesGroupe montage={montage} lecteur={lecteur} fige={fige} />
				: cible === null ? <ReglagesMontage {...commun} format={ecrit.format} />
				: cible.genre === 'transition' ? <ReglagesTransition montage={montage} cible={cible} fige={fige} reglages={reglages} />
				: cible.genre === 'son' ? <ReglagesSon {...commun} montage={montage} lecteur={lecteur} cible={cible} coupee={ecrit.pistes.some(({ id, coupee }) => id === cible.piste && coupee)} />
				: cible.genre !== 'plan' ? <ReglagesDessus key={cible.id} cible={cible} montage={montage} reglages={reglages} />
				: <ReglagesPlan {...commun} cible={cible} muets={ecrit.plans_muets} sansSon={media?.mesures.codec_son == null} photo={photo} onglet={onglet} changerOnglet={changerOnglet} recadrage={recadrage}
					voir={() => { const t = lecteur.instant(); if (t < cible.debutS || t >= cible.finS) lecteur.aller(cible.debutS); }} />}
		</section>
	);
}
