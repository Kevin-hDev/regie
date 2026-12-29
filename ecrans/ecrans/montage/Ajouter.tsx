// La colonne « Ajouter » et le volet qu'elle choisit.
import { AudioLines, Film } from 'lucide-react';
import { useState, type PointerEvent } from 'react';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import type { Apporte } from './pistes/ouPoser.ts';
import type { Apport } from './useApport.ts';
import type { EtatMontage } from './useMontage.ts';
import { VoletMedias } from './VoletMedias.tsx';
import { VoletSons } from './VoletSons.tsx';

const VOLETS = [{ cle: 'medias', nom: T.MEDIAS, icone: Film }, { cle: 'sons', nom: T.SONS, icone: AudioLines }] as const;

/** `prendre` : tirer un fichier ou un son vers les pistes. */
export type Prendre = (evenement: PointerEvent, apporte: Apporte) => void;
export function Ajouter({ montage, apport, instant, prendre }: { montage: EtatMontage; apport: Apport; instant: () => number; prendre: Prendre }) {
	const [ouvert, setOuvert] = useState<'medias' | 'sons'>('medias');
	return (
		<>
			<nav className="rail-ajouts" aria-label={T.COMMANDES_AJOUT}>
				{VOLETS.map(({ cle, nom, icone: Icone }) => (
					<button key={cle} type="button" aria-current={ouvert === cle || undefined} onClick={() => setOuvert(cle)}><Icone className="icone" aria-hidden />{fr(nom)}</button>
				))}
			</nav>
			<section className="ajouts" aria-label={VOLETS.find(({ cle }) => cle === ouvert)!.nom}>
				{ouvert === 'medias' ? <VoletMedias montage={montage} apport={apport} prendre={prendre} /> : <VoletSons montage={montage} instant={instant} prendre={prendre} />}
			</section>
		</>
	);
}
