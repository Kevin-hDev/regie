import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { TITRES } from '../../textes/ecrans.ts';

export function Retours() {
	return <Ecran titre={TITRES.retours} outils={<RechercheGlobale />} />;
}
