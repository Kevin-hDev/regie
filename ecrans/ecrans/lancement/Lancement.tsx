import { Ecran } from '../../coquille/Ecran.tsx';
import { TITRES } from '../../textes/ecrans.ts';

export function Lancement() {
	return <Ecran titre={TITRES.lancement} />;
}
