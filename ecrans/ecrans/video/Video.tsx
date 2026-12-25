import { Ecran } from '../../coquille/Ecran.tsx';
import { TITRES } from '../../textes/ecrans.ts';

export function Video({ id }: { id: string; parametres: URLSearchParams }) {
	return <Ecran key={id} titre={TITRES.video} />;
}
