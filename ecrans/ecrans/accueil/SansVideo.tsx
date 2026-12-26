// L'accueil avant la première vidéo.
import { LoaderCircle } from 'lucide-react';
import { Message } from '../../composants/Zone.tsx';
import { SANS_VIDEO } from '../../textes/accueil.ts';
import { PREPARATION } from '../../textes/lancement.ts';
import { useAjout } from '../lancement/attente.ts';
import { BoutonAjout } from '../videos/Depot.tsx';
import { BoutonNouvelle } from '../videos/NouvelleVideo.tsx';

export function SansVideo() {
	const ajout = useAjout();
	if (ajout !== null && ajout.erreur === null) return <Message icone={LoaderCircle} tourne texte={PREPARATION} />;
	return <Message texte={SANS_VIDEO} action={<div className="pied"><BoutonAjout /><BoutonNouvelle genre="fort" /></div>} />;
}
