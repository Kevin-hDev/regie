import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { TITRES } from '../../textes/ecrans.ts';

export function Reglages() {
	return <Ecran titre={TITRES.reglages} outils={<RechercheGlobale />} />;
}
