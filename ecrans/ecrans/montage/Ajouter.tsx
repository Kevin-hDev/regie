// La colonne « Ajouter » et le volet qu'elle choisit ; quand la fenêtre est étroite, elle mène aussi aux réglages.
import { AudioLines, Film, SlidersHorizontal } from 'lucide-react';
import { useState, type PointerEvent, type ReactNode } from 'react';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { REGLAGES } from '../../textes/reglagesMontage.ts';
import type { Apporte } from './pistes/ouPoser.ts';
import type { Apport } from './useApport.ts';
import type { EtatMontage } from './useMontage.ts';
import type { useVoletReglages } from './useVoletReglages.ts';
import { VoletMedias } from './VoletMedias.tsx';
import { VoletSons } from './VoletSons.tsx';

const VOLETS = [{ cle: 'medias', nom: T.MEDIAS, icone: Film }, { cle: 'sons', nom: T.SONS, icone: AudioLines }] as const;
const REGLER = { cle: 'reglages', nom: REGLAGES, icone: SlidersHorizontal } as const;

/** `prendre` : tirer un fichier ou un son vers les pistes. */
export type Prendre = (evenement: PointerEvent, apporte: Apporte) => void;
type Props = { montage: EtatMontage; apport: Apport; instant: () => number; prendre: Prendre; volets: ReturnType<typeof useVoletReglages>; exporter: ReactNode };
export function Ajouter({ montage, apport, instant, prendre, volets: { devant, mettreDevant }, exporter }: Props) {
	const [ouvert, setOuvert] = useState<'medias' | 'sons'>('medias');
	const ici = devant === 'reglages' ? devant : ouvert;
	const aller = (cle: 'medias' | 'sons' | 'reglages') => { mettreDevant(cle === 'reglages' ? cle : 'ajouts'); if (cle !== 'reglages') setOuvert(cle); };
	return (
		<>
			<nav className="rail-ajouts" aria-label={T.COMMANDES_AJOUT}>
				{[...VOLETS, ...(devant === null ? [] : [REGLER])].map(({ cle, nom, icone: Icone }) => (
					<button key={cle} type="button" aria-current={ici === cle || undefined} onClick={() => aller(cle)}><Icone className="icone" aria-hidden />{fr(nom)}</button>
				))}
				{exporter}
			</nav>
			<section className="ajouts" aria-label={VOLETS.find(({ cle }) => cle === ouvert)!.nom}>
				{ouvert === 'medias' ? <VoletMedias montage={montage} apport={apport} prendre={prendre} /> : <VoletSons montage={montage} instant={instant} prendre={prendre} />}
			</section>
		</>
	);
}
