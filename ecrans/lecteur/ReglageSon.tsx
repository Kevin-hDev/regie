// La vitesse et la coupure du son.
import { Gauge, Volume2, VolumeX } from 'lucide-react';
import { BoutonIcone } from '../composants/Bouton.tsx';
import { Menu } from '../composants/Menu.tsx';
import * as T from '../textes/video.ts';
import { VITESSES, type Lecteur } from './useLecteur.ts';
import { decimale } from '../langue/ponctuation.ts';

export const BoutonMuet = ({ lecteur: { muet, changerMuet } }: { lecteur: Lecteur }) =>
	<BoutonIcone icone={muet ? VolumeX : Volume2} nom={muet ? T.REMETTRE_SON : T.COUPER_SON} aria-pressed={muet} onClick={changerMuet} />;

export function ReglageSon({ lecteur }: { lecteur: Lecteur }) {
	const { vitesse } = lecteur;
	return (
		<>
			<Menu nom={T.vitesse(vitesse)} icone={Gauge} actif={vitesse !== 1} sections={[{ titre: T.VITESSE_TITRE, unSeul: true, entrees: VITESSES.map((valeur) => ({ cle: String(valeur), texte: `× ${decimale(valeur)}`, coche: valeur === vitesse, faire: () => lecteur.changerVitesse(valeur) })) }]} />
			<BoutonMuet lecteur={lecteur} />
		</>
	);
}
