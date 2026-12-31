import { partDe } from '../../../lecteur/Pistes.tsx';
import { bandes } from './cerner.ts';
import type { Cible } from './gestes.ts';
import type { VuePistes } from './PistesMontage.tsx';

/** Le contour des choisis trop étroits pour porter un bouton. */
export const Etroits = ({ parmi, groupe, montres, zoom }: Pick<VuePistes, 'groupe' | 'montres' | 'zoom'> & { parmi: Cible[] }) =>
	groupe.size === 0 ? null : bandes(parmi, groupe, montres, zoom.vue, zoom.pxParS).map(({ debutS, finS }) => <span key={debutS} className="etroits" style={{ left: partDe(debutS, zoom.porteeS), width: partDe(finS - debutS, zoom.porteeS) }} aria-hidden />);
