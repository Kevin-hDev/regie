// Où se posera ce qu'on apporte sur les pistes. Le moteur en décide (`crates/commandes/src/montages/poser.rs`) ; ceci le montre avant.
import { coller } from '../../video/pistes/tirer.ts';
import type { AjoutMontage } from '../../../plateforme/contrat/AjoutMontage.ts';
import type { Id } from '../../../plateforme/contrat/Id.ts';
import type { Montage } from '../../../plateforme/contrat/Montage.ts';
import type { Rayon } from '../../../plateforme/contrat/Rayon.ts';
import { coupeProche, dureeDe, dureeMesuree, imageDe, instantDe } from '../../../montage/temps.ts';
import { cibles } from './gestes.ts';

export type Apporte = { nom: string; ajout: AjoutMontage } & ({ genre: 'plan' } | { genre: 'son'; sorte: Rayon; dureeS: number });
/** `piste` : null, une nouvelle. */
export type Place = { instantS: number; son: { sorte: Rayon; piste: Id | null; finS: number } | null };

const ASSEZ_S = 1e-9;

/** La première piste de cette sorte où rien ne se joue entre ces deux instants. Une piste coupée rendrait muet ce qu'on y pose. */
export function pisteLibre(montage: Montage, sorte: Rayon, debutS: number, finS: number): Id | null {
	const occupees = new Set(cibles(montage).flatMap((cible) => (cible.genre === 'son' && cible.finS > debutS + ASSEZ_S && cible.debutS < finS - ASSEZ_S ? [cible.piste] : [])));
	return montage.pistes.find((piste) => piste.sorte === sorte && !piste.coupee && !occupees.has(piste.id))?.id ?? null;
}

/** Une image va à la coupe la plus proche ; un son, là où on le lâche, ou à l'aimant voisin. */
export function ouPoser(montage: Montage, apporte: Apporte, t: number, aimants: number[], seuilS: number): Place {
	if (apporte.genre === 'plan') return { instantS: coupeProche(montage, t).place, son: null };
	const ips = montage.format.images_par_s;
	const instantS = instantDe(imageDe(Math.max(0, coller(t, aimants, seuilS)), ips), ips);
	const { sorte, dureeS } = apporte;
	const finMontage = montage.plans.length > 0 ? dureeDe(montage, dureeMesuree(montage)) : Infinity;
	return { instantS, son: { sorte, piste: pisteLibre(montage, sorte, instantS, instantS + dureeS), finS: Math.max(instantS, Math.min(finMontage, instantS + dureeS)) } };
}
