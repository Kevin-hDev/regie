// Ce que montrent le volet et les pistes d'un montage où rien n'est encore entré.
import { FolderOpen } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message } from '../../composants/Zone.tsx';
import type { LecteurMontage } from '../../montage/useLecteurMontage.ts';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { ChoisirVideo } from '../videos/ChoisirVideo.tsx';
import { useGestesMontage } from './pistes/useGestesMontage.ts';
import type { Apport } from './useApport.ts';
import type { EtatMontage } from './useMontage.ts';
import { useTouchesMontage } from './useTouchesMontage.ts';

export function VoletVide({ apport, fige }: { apport: Apport; fige: boolean }) {
	const [choisir, setChoisir] = useState(false);
	return (
		<div className="zone-depot">
			<Message icone={FolderOpen} texte={T.VIDE_VOLET} action={!fige && (
				<>
					<Bouton onClick={() => void apport.choisir()}>{T.CHOISIR_FICHIERS}</Bouton>
					<Bouton genre="lien" onClick={() => setChoisir(true)}>{T.PRENDRE_DANS_REGIE}</Bouton>
				</>
			)} />
			{choisir && <ChoisirVideo titre={T.QUELLE_VIDEO} nom={T.QUELLE_VIDEO} quandChoisie={(video) => { setChoisir(false); void apport.prendre(video); }} quandFerme={() => setChoisir(false)} />}
		</div>
	);
}

export function PistesVides({ montage, lecteur }: { montage: EtatMontage; lecteur: LecteurMontage }) {
	// Vidé d'un coup pour être recollé, un montage n'a plus de pistes pour écouter le clavier.
	const gestes = useGestesMontage(montage, lecteur, () => {});
	useTouchesMontage({ montage, lecteur, zoom: null, gestes, exporter: () => {}, occupe: false });
	return (
		<section className="pistes-vides" aria-label={T.AUCUNE_PISTE}>
			<p>{fr(T.AUCUNE_PISTE)}</p>
			<div className="zone-depot"><p>{fr(T.PISTES_VIDES)}</p></div>
		</section>
	);
}
