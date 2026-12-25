import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { TITRES } from '../../textes/ecrans.ts';

export function Accueil() {
	return <Ecran titre={TITRES.accueil} outils={<RechercheGlobale />} />;
}
