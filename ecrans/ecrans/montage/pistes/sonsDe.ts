// Les sons d'une même sorte (voix, musique, bruitages) se tirent entre eux avec les gestes de Musique, dits ensuite en
// changements du montage.
import { PISTES_MAX, SONS_MONTAGE_MAX } from '../../../plateforme/contrat/bornes.ts';
import type { ChangementMontage } from '../../../plateforme/contrat/ChangementMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { PisteMontage } from '../../../plateforme/contrat/PisteMontage.ts';
import type { Rayon } from '../../../plateforme/contrat/Rayon.ts';
import { ecart } from '../../../montage/ecart.ts';
import { dureeMesuree, limiteDe } from '../../../montage/temps.ts';
import type { Cadre, Resultat } from '../../video/pistes/montage.ts';

export type CadreSons = Cadre<PisteMontage>;
export const pistesDe = ({ pistes }: Montage, sorte: Rayon): PisteMontage[] => pistes.filter((piste) => piste.sorte === sorte);

export const cadreDe = (montage: Montage, sorte: Rayon): CadreSons => ({
	pas: 1 / montage.format.images_par_s, partiesMax: SONS_MONTAGE_MAX, pistesMax: PISTES_MAX - (montage.pistes.length - pistesDe(montage, sorte).length),
	dureeDe: dureeMesuree(montage), dureeS: limiteDe(montage, sorte),
	pisteNeuve: (id) => ({ id, sorte, coupee: false, parties: [] }),
});

type Fait = { changements: ChangementMontage[]; choisi: Id | null };
export function surLesSons<R extends Resultat<PisteMontage>>(montage: Montage, sorte: Rayon, calcul: (pistes: PisteMontage[], cadre: CadreSons) => R): Fait | Extract<R, string> {
	const avant = pistesDe(montage, sorte);
	const apres: Resultat<PisteMontage> = calcul(avant, cadreDe(montage, sorte));
	return typeof apres === 'string' ? (apres as Extract<R, string>) : { changements: ecart(avant, apres.pistes), choisi: apres.choisi };
}
