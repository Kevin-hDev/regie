// La colonne « Ajouter » et le volet qu'elle choisit ; quand la fenêtre est étroite, elle mène aussi aux réglages.
import { AudioLines, Blend, Captions, Film, SlidersHorizontal, Type } from 'lucide-react';
import { useState, type PointerEvent, type ReactNode } from 'react';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import * as D from '../../textes/montageDessus.ts';
import { REGLAGES } from '../../textes/reglagesMontage.ts';
import { TRANSITIONS } from '../../textes/transitions.ts';
import type { Apporte } from './pistes/ouPoser.ts';
import type { Apport } from './useApport.ts';
import type { EtatMontage } from './useMontage.ts';
import type { useVoletReglages } from './useVoletReglages.ts';
import { VoletMedias } from './VoletMedias.tsx';
import { VoletSons } from './VoletSons.tsx';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import { VoletTransitions } from './transitions/VoletTransitions.tsx';
import { VoletSousTitres } from './VoletSousTitres.tsx';
import { VoletTextes } from './VoletTextes.tsx';

const VOLETS = [{ cle: 'medias', nom: T.MEDIAS, icone: Film }, { cle: 'sons', nom: T.SONS, icone: AudioLines }, { cle: 'textes', nom: D.TEXTES, icone: Type }, { cle: 'sous-titres', nom: D.SOUS_TITRES, icone: Captions }, { cle: 'transitions', nom: TRANSITIONS, icone: Blend }] as const;
type Volet = (typeof VOLETS)[number]['cle'];
const REGLER = { cle: 'reglages', nom: REGLAGES, icone: SlidersHorizontal } as const;

/** `prendre` : tirer un fichier ou un son vers les pistes. */
export type Prendre = (evenement: PointerEvent, apporte: Apporte) => void;
type Props = { montage: EtatMontage; apport: Apport; instant: () => number; lecteur: LecteurMontage; prendre: Prendre; volets: ReturnType<typeof useVoletReglages>; exporter: ReactNode };
export function Ajouter({ montage, apport, instant, lecteur, prendre, volets: { devant, mettreDevant }, exporter }: Props) {
	const [ouvert, setOuvert] = useState<Volet>('medias');
	const ici = devant === 'reglages' ? devant : ouvert;
	const aller = (cle: Volet | 'reglages') => { mettreDevant(cle === 'reglages' ? cle : 'ajouts'); if (cle !== 'reglages') setOuvert(cle); };
	return (
		<>
			<nav className="rail-ajouts" aria-label={T.COMMANDES_AJOUT}>
				{[...VOLETS, ...(devant === null ? [] : [REGLER])].map(({ cle, nom, icone: Icone }) => (
					<button key={cle} type="button" aria-current={ici === cle || undefined} onClick={() => aller(cle)}><Icone className="icone" aria-hidden />{fr(nom)}</button>
				))}
				{exporter}
			</nav>
			<section className="ajouts" aria-label={VOLETS.find(({ cle }) => cle === ouvert)!.nom}>
				{ouvert === 'medias' ? <VoletMedias montage={montage} apport={apport} prendre={prendre} instant={instant} />
					: ouvert === 'sons' ? <VoletSons montage={montage} instant={instant} prendre={prendre} lecteur={lecteur} />
					: ouvert === 'textes' ? <VoletTextes montage={montage} instant={instant} />
					: ouvert === 'transitions' ? <VoletTransitions montage={montage} instant={instant} />
					: <VoletSousTitres montage={montage} allerA={lecteur.aller} choisirStyle={() => aller('reglages')} />}
			</section>
		</>
	);
}
