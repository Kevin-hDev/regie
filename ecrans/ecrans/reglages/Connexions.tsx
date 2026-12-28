// Les services à connecter. Dans l'exemple, aucun ne se connecte : la page le dit au lieu de rester vide.
import { useLecture } from '../../donnees/useLecture.ts';
import { CONNEXIONS, PAS_DANS_L_EXEMPLE } from '../../textes/categoriesReglages.ts';
import { fr } from '../../textes/francais.ts';
import { useSuiviMetricool } from '../metricool/SuiviMetricool.tsx';
import { ServiceFewchat } from './ServiceFewchat.tsx';
import { ServiceMetricool } from './ServiceMetricool.tsx';

export function Connexions() {
	const metricool = useSuiviMetricool().vu;
	const fewchat = useLecture({ type: 'automations' }).donnees?.fewchat;
	if (metricool?.possible === false && fewchat?.possible === false) {
		return <section aria-label={CONNEXIONS}><h2>{CONNEXIONS}</h2><p>{fr(PAS_DANS_L_EXEMPLE)}</p></section>;
	}
	return <><ServiceMetricool /><ServiceFewchat /></>;
}
