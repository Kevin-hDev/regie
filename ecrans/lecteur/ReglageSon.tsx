// Vitesse, volume et coupure du son.
import { Gauge, Volume2, VolumeX } from 'lucide-react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Curseur } from '../composants/Curseur.tsx';
import { Menu } from '../composants/Menu.tsx';
import * as T from '../textes/video.ts';
import { VITESSES, type Lecteur } from './useLecteur.ts';

export function ReglageSon({ lecteur }: { lecteur: Lecteur }) {
	const { vitesse, muet, volume } = lecteur;
	const entendu = muet ? 0 : Math.round(volume * 100);
	return (
		<>
			<Menu nom={T.vitesse(vitesse)} icone={Gauge} actif={vitesse !== 1} sections={[{ titre: T.VITESSE_TITRE, unSeul: true, entrees: VITESSES.map((valeur) => ({ cle: String(valeur), texte: `× ${String(valeur).replace('.', ',')}`, coche: valeur === vitesse, faire: () => lecteur.changerVitesse(valeur) })) }]} />
			<BoutonIcone icone={muet ? VolumeX : Volume2} nom={muet ? T.REMETTRE_SON : T.COUPER_SON} aria-pressed={muet} onClick={lecteur.changerMuet} />
			<Curseur nom={T.VOLUME} valeur={entendu} min={0} max={100} pas={5} texte={`${entendu} %`} quand={(part) => lecteur.changerVolume(part / 100)} />
		</>
	);
}
