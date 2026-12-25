import { Ecran } from '../../coquille/Ecran.tsx';
import { RechercheGlobale } from '../../coquille/RechercheGlobale.tsx';
import { TITRES } from '../../textes/ecrans.ts';

const VUES = { 'a-trier': TITRES.aTrier, finir: TITRES.finir, toutes: TITRES.toutes, publiees: TITRES.publiees };
export type Vue = keyof typeof VUES;
export const estVue = (vue: string): vue is Vue => Object.hasOwn(VUES, vue);

export function Videos({ vue }: { vue: Vue }) {
	return <Ecran titre={VUES[vue]} outils={<RechercheGlobale />} />;
}
