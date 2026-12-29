// Ce que montrent le volet et les pistes d'un montage où rien n'est encore entré.
import { FolderOpen } from 'lucide-react';
import { useState } from 'react';
import { Bouton } from '../../composants/Bouton.tsx';
import { Message } from '../../composants/Zone.tsx';
import { fr } from '../../textes/francais.ts';
import * as T from '../../textes/montage.ts';
import { ChoisirVideo } from '../videos/ChoisirVideo.tsx';
import type { Apport } from './useApport.ts';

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

export function PistesVides() {
	return (
		<section className="pistes-vides" aria-label={T.AUCUNE_PISTE}>
			<p>{fr(T.AUCUNE_PISTE)}</p>
			<div className="zone-depot"><p>{fr(T.PISTES_VIDES)}</p></div>
		</section>
	);
}
