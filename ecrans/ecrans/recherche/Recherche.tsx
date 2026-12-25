import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { TITRES } from '../../textes/ecrans.ts';

export function Recherche({ texte }: { texte: string }) {
	return <Ecran titre={TITRES.recherche} outils={<RechercheGlobale key={texte} depart={texte} />} />;
}
